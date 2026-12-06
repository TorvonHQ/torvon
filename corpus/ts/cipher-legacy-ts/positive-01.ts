import { createCipheriv } from "crypto";

export const cipher = (key: Buffer, iv: Buffer) => createCipheriv("des-ede3-cbc", key, iv);
