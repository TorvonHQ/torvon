import { sign } from "node:crypto";

export const signature = (data, key) => sign("RSA-SHA256", data, key);
