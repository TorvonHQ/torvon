import { createCipheriv } from "crypto";

export const modern = (key, iv) => createCipheriv("aes-256-gcm", key, iv);
export const table = { des: "legacy", rc4: "legacy" };
