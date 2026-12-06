import { createCipheriv } from "crypto";

// createCipheriv("des-ede3-cbc", key, iv);
/* createDecipheriv("rc4", key, iv); */
const note = 'createCipheriv("bf-cbc", key, iv)';
const text = `createCipher("des", secret)`;
export const unused = createCipheriv;
