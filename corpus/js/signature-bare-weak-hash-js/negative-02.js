import { sign } from "node:crypto";

// sign("sha1", data, key);
export const signature = (data, key) => sign("RSA-SHA1", data, key);
