import assert from 'node:assert/strict';
import { mkdir, mkdtemp, readdir, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { basename, dirname, join } from 'node:path';
import test from 'node:test';

import { collectReleaseAssets } from '../scripts/ci/collect-release-assets.mjs';

const ARTIFACTS = new Map([
    ['android-arm-apk', 'app-arm-release.apk'],
    ['android-arm64-apk', 'app-arm64-release.apk'],
    ['ios-arm64-ipa', 'TauriTavern.ipa'],
    ['ios-arm64-TestFlight-ipa', 'TauriTavern.ipa'],
    ['web', 'web.zip'],
]);

const EXPECTED_RELEASE_ASSETS = [
    'TauriTavern-2.2.0-android-arm64-v8a.apk',
    'TauriTavern-2.2.0-android-armeabi-v7a.apk',
    'TauriTavern-2.2.0-ios-arm64.ipa',
    'TauriTavern-2.2.0-ios-arm64-TestFlight.ipa',
    'TauriTavern-2.2.0-web.zip',
].sort();

async function createArtifacts(root, prefix, omittedSuffix) {
    for (const [suffix, relativeFile] of ARTIFACTS) {
        if (suffix === omittedSuffix) {
            continue;
        }
        const file = join(root, `${prefix}${suffix}`, relativeFile);
        await mkdir(dirname(file), { recursive: true });
        await writeFile(file, suffix);
    }
}

test('collectReleaseAssets publishes the complete naming contract', async (t) => {
    const root = await mkdtemp(join(tmpdir(), 'tauritavern-release-assets-'));
    t.after(() => rm(root, { recursive: true, force: true }));

    const inputDirectory = join(root, 'dist');
    const outputDirectory = join(root, 'release-assets');
    const artifactPrefix = 'TauriTavern-2.2.0-';
    await createArtifacts(inputDirectory, artifactPrefix);

    const assets = await collectReleaseAssets({ inputDirectory, outputDirectory, artifactPrefix });

    assert.deepEqual(assets.map((asset) => basename(asset)), EXPECTED_RELEASE_ASSETS);
    assert.deepEqual((await readdir(outputDirectory)).sort(), EXPECTED_RELEASE_ASSETS);
});

test('collectReleaseAssets fails before publishing an incomplete release set', async (t) => {
    const root = await mkdtemp(join(tmpdir(), 'tauritavern-release-assets-'));
    t.after(() => rm(root, { recursive: true, force: true }));

    const inputDirectory = join(root, 'dist');
    const outputDirectory = join(root, 'release-assets');
    const artifactPrefix = 'TauriTavern-20260726-canary-';
    await createArtifacts(inputDirectory, artifactPrefix, 'web');

    await assert.rejects(
        collectReleaseAssets({ inputDirectory, outputDirectory, artifactPrefix }),
        { message: 'Missing workflow artifacts: TauriTavern-20260726-canary-web' },
    );
    await assert.rejects(readdir(outputDirectory), { code: 'ENOENT' });
});
