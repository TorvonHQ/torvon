export const digest = (data) => crypto.subtle.digest("SHA-1", data);
