import { createHash, createHmac } from "node:crypto";

export const a = createHash("md5");
export const b = createHash("sha256");
export const c = createHmac("md5", secret);
export const d = createHmac("sha1", secret);
export const e = createHmac("sha512", secret);
