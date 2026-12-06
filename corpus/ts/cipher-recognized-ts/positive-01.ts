import { createCipheriv } from "crypto";

export const cipher = (key: Buffer, iv: Buffer) => createCipheriv("aes-256-gcm", key, iv);
