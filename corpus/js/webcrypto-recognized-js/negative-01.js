// crypto.subtle.digest("SHA-256", data);
/* subtle.generateKey({ name: "AES-GCM", length: 256 }, true, []); */
const note = 'subtle.digest("SHA-512", data)';
const text = `subtle.generateKey({ name: "HMAC" })`;
export const unused = crypto.subtle;
