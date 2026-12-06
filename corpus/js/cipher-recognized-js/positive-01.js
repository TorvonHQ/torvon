import { createCipheriv } from "crypto";

export const cipher = (key, iv) => createCipheriv("aes-256-gcm", key, iv);
