export const digest = (data) => crypto.subtle.digest("SHA-256", data);
