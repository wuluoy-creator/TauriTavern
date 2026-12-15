// @ts-check

/** @type {Set<(batch: TauriTavernWorldInfoActivationBatch) => void>} */
const subscribers = new Set();

/** @type {TauriTavernWorldInfoActivationBatch | null} */
let lastActivation = null;

/**
 * @param {unknown} position
 * @returns {TauriTavernWorldInfoActivationPosition | undefined}
 */
function normalizePosition(position) {
    switch (Number(position)) {
        case 0:
            return 'before';
        case 1:
            return 'after';
        case 2:
            return 'an_top';
        case 3:
            return 'an_bottom';
        case 4:
            return 'depth';
        case 5:
            return 'em_top';
        case 6:
            return 'em_bottom';
        case 7:
            return 'outlet';
        default:
            return undefined;
    }
}

/**
 * @param {any} entry
 */
function normalizeDisplayName(entry) {
    const comment = String(entry?.comment || '').trim();
    if (comment) {
        return comment;
    }

    if (Array.isArray(entry?.key)) {
        const key = entry.key.find((/** @type {any} */ value) => String(value || '').trim());
        if (key !== undefined) {
            return String(key).trim();
        }
    }

    return String(entry?.uid ?? '').trim();
}

/** @param {any} entry */
function normalizeEntry(entry) {
    const position = normalizePosition(entry?.position);
    return {
        world: typeof entry?.world === 'string' ? entry.world : '',
        uid: typeof entry?.uid === 'number' ? entry.uid : String(entry?.uid ?? '').trim(),
        displayName: normalizeDisplayName(entry),
        constant: Boolean(entry?.constant),
        content: String(entry?.content || ''),
        ...(position ? { position } : {}),
    };
}

/**
 * Records the result of a completed scan and returns the full capture for prompt assembly.
 * @param {string} trigger
 * @param {ReadonlySet<any>} activatedEntries
 * @param {boolean} isDryRun
 */
export function completeWorldInfoActivation(trigger, activatedEntries, isDryRun) {
    const timestampMs = Date.now();
    trigger = String(trigger || 'normal').trim() || 'normal';
    const entries = Array.from(activatedEntries, normalizeEntry);
    if (!isDryRun) {
        const summary = {
            timestampMs,
            trigger,
            entries: entries.map(({ content, ...entry }) => entry),
        };
        lastActivation = summary;
        for (const handler of subscribers) {
            try {
                handler(summary);
            } catch (error) {
                console.error('World Info activation subscriber failed', error);
            }
        }
    }
    return { timestampMs, trigger, entries };
}

export function getLastWorldInfoActivation() {
    return lastActivation;
}

/** @param {(batch: TauriTavernWorldInfoActivationBatch) => void} handler */
export function subscribeWorldInfoActivations(handler) {
    if (typeof handler !== 'function') {
        throw new Error('handler must be a function');
    }

    subscribers.add(handler);
    return () => subscribers.delete(handler);
}
