import { sign } from "node:crypto";

// sign("sha1", data, key);
export const signature = (data: Buffer, key: Buffer) => sign("RSA-SHA1", data, key);
