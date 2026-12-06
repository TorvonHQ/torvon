export const digest = (data: ArrayBuffer) => crypto.subtle.digest("SHA-256", data);
