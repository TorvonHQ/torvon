import { sign } from "node:crypto";

export const signature = (data: Buffer, key: Buffer) => sign("RSA-SHA256", data, key);
