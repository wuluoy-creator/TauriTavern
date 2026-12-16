import { expect, onTestFinished, test } from '@rstest/core';
import { createFrontend } from '../helpers/frontend.mjs';

async function openWorldInfo(entries, settings = {}, countText = text => ({ count: text.length, fallback: false })) {
    const { window, load, startHost, close } = await createFrontend();
    onTestFinished(close);
    const tokenRequests = [];
    const invoke = window.__TAURI__.core.invoke;
    window.__TAURI__.core.invoke = async (command, args, options) => {
        if (command === 'count_token_prefixes') {
            const { base, suffixes, stop_at } = args.dto;
            tokenRequests.push({ command, dto: args.dto });
            let prefix = base;
            let result;
            const token_counts = suffixes.map(suffix => {
                if (result && stop_at !== null && result.count >= stop_at) return result.count;
                prefix += suffix;
                result = countText(prefix);
                return result.count;
            });
            return { token_counts, fallback: result?.fallback ?? false };
        }
        if (command === 'count_text_tokens') {
            tokenRequests.push({ command, dto: args.dto });
            return countText(args.dto.text);
        }
        return invoke(command, args, options);
    };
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
        if (options.url?.startsWith('/api/tokenizers/openai/count-batch?')) {
            const messages = JSON.parse(options.data);
            return Promise.resolve({ token_counts: messages.map(({ content }) => content.length) });
        }
        return ajax(options);
    };
    return { window, worldInfo, main, load, tokenRequests };
}

async function useLocalTokenizer({ main, load }) {
    main.changeMainAPI('textgenerationwebui');
    const tokenizer = await load('scripts/tokenizers.js');
    const { power_user } = await load('scripts/power-user.js');
    power_user.tokenizer = tokenizer.tokenizers.GPT2;
    return tokenizer;
}

const uids = ({ entries }) => entries.map(({ uid }) => uid);

test('local tokenization counts a full World Info batch in one request and keeps useful counts for the next scan', async () => {
    const base = '共享前缀🌿\n';
    const suffixes = Array.from({ length: 64 }, (_, i) => `世界🌎-${String(i).padStart(2, '0')}\n`);
    const budget = base.length + 16 * suffixes[0].length;
    const front = await openWorldInfo([
        { key: ['start'], content: base.trimEnd(), ignoreBudget: true },
        ...suffixes.map(suffix => ({ key: ['start'], content: suffix.trimEnd() })),
    ]);
    await useLocalTokenizer(front);
    const { worldInfo, tokenRequests } = front;

    const scan = async limit => (await worldInfo.getWorldInfoPrompt(['start'], limit, true)).worldInfoActivation;
    const first = await scan(budget);
    expect(uids(first)).toEqual(Array.from({ length: 16 }, (_, i) => i));
    expect(tokenRequests).toEqual([{ command: 'count_token_prefixes', dto: {
        model: 'gpt2', mode: 'plain_text', base, suffixes, stop_at: budget,
    } }]);

    tokenRequests.length = 0;
    expect(uids(await scan(budget))).toEqual(uids(first));
    expect(tokenRequests).toEqual([]);

    // A larger budget must count beyond the old cutoff, where the previous response held placeholders.
    expect(uids(await scan(budget + 2 * suffixes[0].length))).toEqual(Array.from({ length: 18 }, (_, i) => i));
    expect(tokenRequests).toHaveLength(1);
    expect(tokenRequests[0].dto.base).toBe(base + suffixes.slice(0, 16).join(''));
});

test('a cached prefix takes precedence over the fallback model while the requested tokenizer is unavailable', async () => {
    const base = '设定🌿\n';
    const suffixes = ['第一项\n', '第二项\n', '第三项\n'];
    const cachedPrefix = base + suffixes[0] + suffixes[1];
    const budget = cachedPrefix.length + 1;
    let fallback = false;
    const front = await openWorldInfo([], {}, text => ({ count: text.length + (fallback ? 1 : 0), fallback }));
    const tokenizer = await useLocalTokenizer(front);
    expect(await tokenizer.getTokenCountAsync(cachedPrefix)).toBe(cachedPrefix.length);

    const { tokenRequests } = front;
    tokenRequests.length = 0;
    fallback = true;
    const firstPrefix = base + suffixes[0];
    const finalPrefix = cachedPrefix + suffixes[2];
    expect(await tokenizer.getTokenPrefixCountsAsync(base, suffixes, undefined, budget)).toEqual([
        firstPrefix.length + 1, cachedPrefix.length, finalPrefix.length + 1,
    ]);
    expect(tokenRequests).toHaveLength(1);

    fallback = false;
    expect(await tokenizer.getTokenCountAsync(firstPrefix)).toBe(firstPrefix.length);
});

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
