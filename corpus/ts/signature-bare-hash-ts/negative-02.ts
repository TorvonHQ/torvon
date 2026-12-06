import { sign } from "node:crypto";

// sign("sha512", data, key);
export const signature = (data: Buffer, key: Buffer) => sign("RSA-SHA256", data, key);
