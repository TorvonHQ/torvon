import { sign } from "node:crypto";

export const signature = (data: Buffer, key: Buffer) => sign("sha512", data, key);
