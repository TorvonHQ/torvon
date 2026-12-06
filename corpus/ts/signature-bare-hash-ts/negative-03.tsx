import { sign } from "node:crypto";

// crypto.sign("sha512", data, key);
const note = 'sign("sha512", data, key)';
export const Help = () => <p>Call sign("sha512", data, key) to sign.</p>;
export const keep = [sign, note];
