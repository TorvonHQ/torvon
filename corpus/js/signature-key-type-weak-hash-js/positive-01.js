import { sign } from "node:crypto";

export const signature = (data, key) => sign("RSA-SHA1", data, key);
