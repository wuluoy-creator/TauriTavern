import { expect, onTestFinished, test } from '@rstest/core';
import { createFrontend } from '../helpers/frontend.mjs';

async function openWorldInfo(entries, settings = {}) {
    const { window, load, startHost, close } = await createFrontend();
    onTestFinished(close);
    await startHost();
    const main = await load('script.js');
    const worldInfo = await load('scripts/world-info.js');
    worldInfo.setWorldInfoSettings({
        world_info: ['Lore'],
        world_info_budget: 100,
        world_info_recursive: true,
        ...settings,
    }, { world_names: ['Lore'] });
    worldInfo.worldInfoCache.set('Lore', {
        entries: Object.fromEntries(entries.map((entry, uid) => [uid, {
            ...structuredClone(worldInfo.newWorldInfoEntryTemplate),
            uid,
            order: 100 - uid,
            ...entry,
        }])),
    });

    main.changeMainAPI('openai');
    const ajax = window.jQuery.ajax;
    window.jQuery.ajax = options => {
        if (options.url?.startsWith('/api/tokenizers/openai/count-prefix-batch?')) {
            let { base, suffixes } = JSON.parse(options.data);
            return Promise.resolve({ token_counts: suffixes.map(suffix => (base += suffix).length) });
        }
        if (options.url?.startsWith('/api/tokenizers/openai/count-batch?')) {
            const messages = JSON.parse(options.data);
            return Promise.resolve({ token_counts: messages.map(({ content }) => content.length) });
        }
        return ajax(options);
    };
    return { window, worldInfo, main };
}

const uids = ({ entries }) => entries.map(({ uid }) => uid);

test('recursive world info charges the accepted prefix and only scans accepted recursive entries', async () => {
    const { window, worldInfo } = await openWorldInfo([
        { key: ['start'], content: 'bridge' },
        { key: ['start'], content: 'spent key', preventRecursion: true },
        { key: ['bridge'], content: 'ghost-key', useProbability: true, probability: 50 },
        { key: ['bridge'], content: 'exempt', ignoreBudget: true },
        { key: ['ghost-key'], content: 'ghost follow-up', delayUntilRecursion: 2, ignoreBudget: true },
        { key: ['exempt'], content: 'exempt follow-up', delayUntilRecursion: 1, ignoreBudget: true },
        { key: ['spent key'], content: 'blocked by preventRecursion', ignoreBudget: true },
        { key: ['start'], content: 'free', order: 101, ignoreBudget: true },
    ], { world_info_budget_cap: 30 });
    window.Math.random = () => 0.25;

    const result = await worldInfo.getWorldInfoPrompt(['start'], 100, true);

    expect(uids(result.worldInfoActivation)).toEqual([7, 0, 1, 3, 5]);
    expect(result.worldInfoBefore).toBe('exempt follow-up\nexempt\nspent key\nbridge\nfree');
});

test('overlapping inclusion groups exclude only conflicts across the whole scan', async () => {
    const { worldInfo } = await openWorldInfo([
        { key: ['start'], group: 'red, blue', content: 'overlapping loser' },
        { key: ['start'], group: 'red', groupOverride: true, content: 'red winner' },
        { key: ['start'], group: 'blue', groupOverride: true, content: 'blue winner' },
        { key: ['start'], content: 'ungrouped' },
        { key: ['start'], group: 'jade , pearl', content: 'next marker' },
        { key: ['next marker'], group: 'pearl', content: 'late conflict' },
        { key: ['next marker'], group: 'gold', content: 'late winner' },
    ]);

    const result = await worldInfo.getWorldInfoPrompt(['start'], 200, true);

    expect(uids(result.worldInfoActivation)).toEqual([1, 2, 3, 4, 6]);
});

test('world info subscriptions receive the final capped and empty scans, while previews stay local', async () => {
    const { window, worldInfo, main } = await openWorldInfo([
        { key: ['start'], content: 'cascade' },
        { key: ['cascade'], content: 'second pass' },
    ], { world_info_max_recursion_steps: 1 });
    const api = window.__TAURITAVERN__.api.worldInfo;
    const batches = [];
    const unsubscribe = await api.subscribeActivations(batch => batches.push(batch));
    expect(await api.getLastActivation()).toBeNull();
    main.eventSource.once(main.event_types.WORLDINFO_SCAN_DONE, ({ activated }) => {
        activated.entries.values().next().value.comment = 'Annotated by the scan listener';
    });

    const result = await worldInfo.getWorldInfoPrompt(['start'], 100, false);
    const summary = {
        ...result.worldInfoActivation,
        entries: [{ world: 'Lore', uid: 0, displayName: 'Annotated by the scan listener', constant: false, position: 'before' }],
    };
    expect(result.worldInfoActivation.entries[0].content).toBe('cascade');
    expect(batches).toEqual([summary]);
    expect(await api.getLastActivation()).toEqual(summary);

    const preview = await worldInfo.getWorldInfoPrompt(['cascade'], 100, true);
    expect(uids(preview.worldInfoActivation)).toEqual([1]);
    expect(batches).toHaveLength(1);
    expect(await api.getLastActivation()).toEqual(summary);

    worldInfo.selected_world_info.length = 0;
    await worldInfo.getWorldInfoPrompt(['start'], 100, false);
    expect(batches.map(uids)).toEqual([[0], []]);
    expect(await api.getLastActivation()).toEqual(batches[1]);
    unsubscribe();
});
