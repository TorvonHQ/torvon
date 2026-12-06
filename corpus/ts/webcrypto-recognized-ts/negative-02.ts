export const weak = crypto.subtle.digest("SHA-1", new ArrayBuffer(0));
export const pair = crypto.subtle.generateKey({ name: "RSA-OAEP", modulusLength: 2048 }, true, []);
