import { createCipheriv } from "node:crypto";

export const cipher = (key: Buffer, iv: Buffer) => createCipheriv("aes-128-cbc", key, iv);
