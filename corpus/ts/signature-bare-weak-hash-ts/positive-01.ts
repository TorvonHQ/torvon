import { sign } from "node:crypto";

export const signature = (data: Buffer, key: Buffer) => sign("sha1", data, key);
