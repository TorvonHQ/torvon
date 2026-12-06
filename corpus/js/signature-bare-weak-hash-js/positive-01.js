import { sign } from "node:crypto";

export const signature = (data, key) => sign("sha1", data, key);
