const HASH = "SHA-1";

export const digest = (data) => globalThis.crypto.subtle.digest(HASH, data);
