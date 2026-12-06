import { sign } from "node:crypto";

// crypto.sign("RSA-SHA1", data, key);
const note = 'sign("RSA-SHA1", data, key)';
export const Help = () => <p>Call sign("RSA-SHA1", data, key) to sign.</p>;
export const keep = [sign, note];
