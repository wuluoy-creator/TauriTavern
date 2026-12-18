import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { measure } from './measure.mjs';

const baselineFile = fileURLToPath(new URL('baseline.json', import.meta.url));
const args = process.argv.slice(process.argv[2] === '--' ? 3 : 2);
const update = args.length === 1 && args[0] === '--update';
if (args.length && !update) throw new Error('Usage: pnpm run test:perf [--update]');

// The slack absorbs small frame and layout differences.
const slack = expected => Math.max(2, Math.ceil(expected * 0.1));
const keys = (...objects) => [...new Set(objects.flatMap(object => Object.keys(object ?? {})))];

function compare(expected, actual) {
    const changes = [];
    if (expected.chromium !== actual.chromium) changes.push(`Chromium: ${expected.chromium} -> ${actual.chromium}`);
    for (const step of keys(expected.steps, actual.steps)) {
        for (const layer of keys(expected.steps[step], actual.steps[step])) {
            const before = expected.steps[step]?.[layer], after = actual.steps[step]?.[layer];
            if (!before || !after) {
                changes.push(`${step} ${layer}: ${before ? 'no longer measured' : 'not in the baseline'}`);
                continue;
            }
            for (const counter of keys(before, after)) {
                const was = before[counter], is = after[counter];
                if (was === undefined || is === undefined || Math.abs(is - was) > slack(was)) {
                    changes.push(`${step} ${layer} ${counter}: ${was} -> ${is}`);
                }
            }
        }
    }
    return changes;
}

if (process.platform !== 'linux') {
    if (update) throw new Error('The performance baseline is recorded on the Linux test runner.');
    console.log('Performance replay requires the Linux test runner (deterministic Chromium and Callgrind).');
} else {
    const baseline = existsSync(baselineFile) ? JSON.parse(readFileSync(baselineFile, 'utf8')) : null;
    const rust = update ? undefined : baseline?.rust;
    if (rust) execFileSync('rustup', ['toolchain', 'install', rust, '--profile', 'minimal'], { stdio: 'inherit' });
    const current = await measure({ rust });
    const recorded = `${JSON.stringify(current, null, 4)}\n`;
    if (update) {
        writeFileSync(baselineFile, recorded);
        console.log(`Android performance baseline recorded: ${Object.keys(current.steps).length} steps with Chromium ${current.chromium} and Rust ${current.rust}`);
    } else if (!baseline) {
        console.warn(`Android performance replay measured ${Object.keys(current.steps).length} steps; no comparison baseline has been recorded. Record it with \`pnpm run test:perf -- --update\` on the test runner.\n${recorded}`);
    } else {
        const changes = compare(baseline, current);
        if (changes.length) {
            console.error(`Performance counters moved past the baseline. Fix the regression or record an intended change with \`pnpm run test:perf -- --update\`:\n  ${changes.join('\n  ')}\n${recorded}`);
            process.exitCode = 1;
        } else {
            console.log(`Performance baseline: ${Object.keys(current.steps).length} steps match with Chromium ${current.chromium} and Rust ${current.rust}`);
        }
    }
}
