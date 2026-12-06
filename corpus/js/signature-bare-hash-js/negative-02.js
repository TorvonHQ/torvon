import { sign } from "node:crypto";

// sign("sha512", data, key);
export const signature = (data, key) => sign("RSA-SHA256", data, key);
