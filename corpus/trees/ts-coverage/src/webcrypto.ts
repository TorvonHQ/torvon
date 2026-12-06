export const key = crypto.subtle.generateKey({ name: "RSA-PSS", modulusLength: 3072, hash: "SHA-256" }, true, ["sign"]);
export const curve = crypto.subtle.generateKey({ name: "ECDSA", namedCurve: "P-384" }, true, ["sign"]);
export const weak = crypto.subtle.digest("SHA-1", data);
export const strong = crypto.subtle.digest("SHA-512", data);
export const aes = crypto.subtle.generateKey({ name: "AES-GCM", length: 256 }, true, ["encrypt"]);
