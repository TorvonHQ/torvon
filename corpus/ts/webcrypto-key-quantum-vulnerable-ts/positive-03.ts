const ALGORITHM = "RSA-PSS";
const BITS = 3072;

export const pair = window.crypto.subtle.generateKey({ name: ALGORITHM, modulusLength: BITS, hash: "SHA-384" }, true, ["sign"]);
