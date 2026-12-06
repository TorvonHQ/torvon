import { sign } from "node:crypto";

// crypto.sign("sha1", data, key);
const note = 'sign("sha1", data, key)';
export const Help = () => <p>Call sign("sha1", data, key) to sign.</p>;
export const keep = [sign, note];
