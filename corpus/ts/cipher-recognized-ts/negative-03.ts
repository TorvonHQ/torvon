import { createCipheriv } from "crypto";

export const legacy = (key: Buffer, iv: Buffer) => createCipheriv("des-ede3-cbc", key, iv);
export const table = { aes: "modern" };
