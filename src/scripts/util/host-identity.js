// @ts-check

/** @typedef {'android' | 'ios'} HostPlatform */
/** @typedef {{ platform: HostPlatform, kind: 'mobile' }} HostIdentity */

/** @returns {HostPlatform} */
export function hostPlatform() {
    const value = globalThis.__TAURITAVERN_HOST__;
    if (!value) {
        throw new Error('TauriTavern host identity is missing');
    }
    return value.platform;
}
