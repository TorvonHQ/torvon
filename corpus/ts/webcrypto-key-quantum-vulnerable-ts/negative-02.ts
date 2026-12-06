export const key = crypto.subtle.generateKey({ name: "AES-GCM", length: 256 }, true, ["encrypt"]);
export const mac = crypto.subtle.generateKey({ name: "HMAC", hash: "SHA-256" }, true, ["sign"]);
