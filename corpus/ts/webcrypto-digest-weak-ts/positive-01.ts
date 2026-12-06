export const digest = (data: ArrayBuffer) => crypto.subtle.digest("SHA-1", data);
