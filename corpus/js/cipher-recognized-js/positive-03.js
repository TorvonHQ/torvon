import { createCipheriv } from "node:crypto";

export const cipher = (key, iv) => createCipheriv("aes-128-cbc", key, iv);
