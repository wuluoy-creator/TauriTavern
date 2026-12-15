// @ts-check

/**
 * @param {{ world: string; uid: string | number }} ref
 */
export async function openWorldInfoEntry(ref) {
    const { openWorldInfoEntry } = await import('../../../../scripts/world-info.js');
    if (typeof openWorldInfoEntry !== 'function') {
        throw new Error('world-info openWorldInfoEntry() is unavailable');
    }

    return openWorldInfoEntry(ref.world, ref.uid);
}
