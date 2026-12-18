// @ts-check
import { encodeBytesToBase64 } from '../../binary-utils.js';
import { hostPlatform } from '../../../../scripts/util/host-identity.js';
import { BYTE_HEADERS } from '../../kernel/byte-protocol.js';

/** Encode the byte body shared by upload and commit commands. @param {Uint8Array} bytes */
export function encodeIpcByteBody(bytes) {
    const platform = hostPlatform();
    switch (platform) {
        case 'android':
            return { body: { data: encodeBytesToBase64(bytes) }, headers: { [BYTE_HEADERS.encoding]: 'base64' } };
        case 'ios':
            return { body: bytes, headers: {} };
        default:
            throw new Error(`Unsupported byte transport platform: ${platform}`);
    }
}
