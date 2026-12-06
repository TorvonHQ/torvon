import { createCipheriv } from "crypto";

// createCipheriv("aes-256-gcm", key, iv);
/* createDecipheriv("chacha20-poly1305", key, iv); */
const note = 'createCipheriv("aes-128-cbc", key, iv)';
const text = `createCipher("aes-256-ctr", secret)`;
export const unused = createCipheriv;
