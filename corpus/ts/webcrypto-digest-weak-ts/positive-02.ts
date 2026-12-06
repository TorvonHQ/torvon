const HASH = "SHA-1";

export const digest = (data: ArrayBuffer) => globalThis.crypto.subtle.digest(HASH, data);
