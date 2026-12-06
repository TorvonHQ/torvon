import { sign } from "node:crypto";

export const signature = (data, key) => sign("sha512", data, key);
