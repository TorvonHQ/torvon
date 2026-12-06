import { sign } from "node:crypto";

// crypto.sign("RSA-SHA256", data, key);
const note = 'sign("RSA-SHA256", data, key)';
export const Help = () => <p>Call sign("RSA-SHA256", data, key) to sign.</p>;
export const keep = [sign, note];
