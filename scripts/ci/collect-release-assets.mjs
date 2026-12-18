#!/usr/bin/env node

import { constants } from 'node:fs';
import { copyFile, mkdir, readdir } from 'node:fs/promises';
import { basename, extname, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

// tauri-action exposes platform-specific artifact tokens. Keep that vocabulary
// at the CI boundary and publish a stable, project-owned naming contract.
const RELEASE_ASSETS = new Map([
    ['android-arm-apk', 'android-armeabi-v7a.apk'],
    ['android-arm64-apk', 'android-arm64-v8a.apk'],
    ['ios-arm64-ipa', 'ios-arm64.ipa'],
    ['ios-arm64-TestFlight-ipa', 'ios-arm64-TestFlight.ipa'],
    ['web', 'web.zip'],
]);

async function listFiles(directory) {
    const entries = await readdir(directory, { withFileTypes: true });
    const files = [];

    for (const entry of entries) {
        const path = join(directory, entry.name);
        if (entry.isDirectory()) {
            files.push(...await listFiles(path));
        } else if (entry.isFile()) {
            files.push(path);
        } else {
            throw new Error(`Unsupported entry in workflow artifact: ${path}`);
        }
    }

    return files;
}

function validatePrefix(prefix) {
    if (!prefix || prefix === '.' || basename(prefix) !== prefix || !prefix.endsWith('-')) {
        throw new Error(`Release asset prefix must be a filename prefix ending in "-", received: ${prefix || '(empty)'}`);
    }
}

export async function collectReleaseAssets({ inputDirectory, outputDirectory, artifactPrefix }) {
    validatePrefix(artifactPrefix);

    const entries = await readdir(inputDirectory, { withFileTypes: true });
    const artifacts = entries.filter((entry) => entry.name.startsWith(artifactPrefix));
    if (artifacts.length === 0) {
        throw new Error(`No workflow artifacts found with prefix ${artifactPrefix}`);
    }

    const found = new Set();
    const copies = [];

    for (const artifact of artifacts) {
        if (!artifact.isDirectory()) {
            throw new Error(`Workflow artifact is not a directory: ${join(inputDirectory, artifact.name)}`);
        }

        const artifactSuffix = artifact.name.slice(artifactPrefix.length);
        const releaseSuffix = RELEASE_ASSETS.get(artifactSuffix);
        if (!releaseSuffix) {
            throw new Error(`Unknown workflow artifact: ${artifact.name}`);
        }

        const files = await listFiles(join(inputDirectory, artifact.name));
        if (files.length !== 1) {
            throw new Error(`Expected one file in ${artifact.name}, found ${files.length}`);
        }
        if (extname(files[0]) !== extname(releaseSuffix)) {
            throw new Error(`Unexpected file type in ${artifact.name}: ${files[0]}`);
        }

        found.add(artifactSuffix);
        copies.push({
            source: files[0],
            destination: join(outputDirectory, `${artifactPrefix}${releaseSuffix}`),
        });
    }

    const missing = [...RELEASE_ASSETS.keys()].filter((suffix) => !found.has(suffix));
    if (missing.length > 0) {
        throw new Error(`Missing workflow artifacts: ${missing.map((suffix) => artifactPrefix + suffix).join(', ')}`);
    }

    const created = await mkdir(outputDirectory, { recursive: true });
    if (created === undefined) {
        throw new Error(`Release asset output directory already exists: ${outputDirectory}`);
    }

    for (const { source, destination } of copies) {
        await copyFile(source, destination, constants.COPYFILE_EXCL);
    }

    return copies.map(({ destination }) => destination).sort();
}

async function main() {
    const args = process.argv.slice(2);
    if (args.length !== 3 || args.some((arg) => !arg)) {
        throw new Error(
            'Usage: collect-release-assets.mjs <workflow-artifacts-dir> <release-assets-dir> <artifact-prefix>',
        );
    }

    const [inputDirectory, outputDirectory, artifactPrefix] = args;
    const assets = await collectReleaseAssets({
        inputDirectory: resolve(inputDirectory),
        outputDirectory: resolve(outputDirectory),
        artifactPrefix,
    });
    process.stdout.write(`${assets.join('\n')}\n`);
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
    await main();
}
