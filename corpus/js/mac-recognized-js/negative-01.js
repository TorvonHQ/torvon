import { createHmac } from "crypto";

// createHmac("sha256", key);
/* createHmac("sha512", key); */
const note = 'createHmac("sha3-256", key)';
const text = `createHmac("sha384", key)`;
export const unused = createHmac;
