import test from 'node:test';
import assert from 'node:assert/strict';

import {
    canPrefetchWorldInfoTokenCount,
    getWorldInfoTokenPrefetchBatch,
} from '../src/scripts/world-info-token-prefetch.js';

test('World info token prefetch rejects behavior-sensitive entries', () => {
    assert.equal(canPrefetchWorldInfoTokenCount({ content: '', ignoreBudget: false, useProbability: false }), true);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: 'plain', ignoreBudget: true, useProbability: false }), false);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: 'plain', ignoreBudget: false, useProbability: true, probability: 50 }), false);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: 'plain', ignoreBudget: false, useProbability: true, probability: 100 }), true);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: '{{user}}', ignoreBudget: false, useProbability: false }), false);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: '<USER>', ignoreBudget: false, useProbability: false }), false);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: '<charIfNotGroup>', ignoreBudget: false, useProbability: false }), false);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: '{"name":"Alice"}', ignoreBudget: false, useProbability: false }), true);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: '<section>plain HTML</section>', ignoreBudget: false, useProbability: false }), true);
    assert.equal(canPrefetchWorldInfoTokenCount({ content: 'score < limit', ignoreBudget: false, useProbability: false }), true);
});

test('World info token prefetch keeps only the contiguous safe prefix in activation order', () => {
    const entries = [
        { uid: 1, content: 'first', ignoreBudget: false, useProbability: false },
        { uid: 2, content: '', ignoreBudget: false, useProbability: false },
        { uid: 3, content: '{{dynamic}}', ignoreBudget: false, useProbability: false },
        { uid: 4, content: 'later', ignoreBudget: false, useProbability: false },
    ];

    const batch = getWorldInfoTokenPrefetchBatch(entries, 0);
    assert.deepEqual(batch.entries, entries.slice(0, 2));
    assert.deepEqual(batch.suffixes, ['first\n', '\n']);
    assert.deepEqual(entries.map(entry => entry.uid), [1, 2, 3, 4]);

    const laterBatch = getWorldInfoTokenPrefetchBatch(entries, 3);
    assert.deepEqual(laterBatch.entries, [entries[3]]);
    assert.deepEqual(laterBatch.suffixes, ['later\n']);
});

test('World info token prefetch keeps the native request bounded to 64 entries', () => {
    const entries = Array.from({ length: 70 }, (_, index) => ({
        uid: index,
        content: `entry-${index}`,
        ignoreBudget: false,
        useProbability: false,
    }));

    const batch = getWorldInfoTokenPrefetchBatch(entries, 0);
    assert.equal(batch.entries.length, 64);
    assert.equal(batch.suffixes.length, 64);
    assert.equal(batch.entries.at(-1), entries[63]);
});
