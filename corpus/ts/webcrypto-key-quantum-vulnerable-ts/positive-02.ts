const { subtle } = globalThis.crypto;

export const pair = subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, true, ["sign", "verify"]);
