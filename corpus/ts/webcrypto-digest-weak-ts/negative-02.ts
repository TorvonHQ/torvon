export const digest = (data: ArrayBuffer) => crypto.subtle.digest("SHA-256", data);
export const key = crypto.subtle.generateKey({ name: "HMAC", hash: "SHA-512" }, true, ["sign"]);
