export const key = crypto.subtle.generateKey({ name: "HMAC", hash: "SHA-1" }, true, ["sign"]);
