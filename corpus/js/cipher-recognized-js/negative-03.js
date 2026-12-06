import { createCipheriv } from "crypto";

export const legacy = (key, iv) => createCipheriv("des-ede3-cbc", key, iv);
export const table = { aes: "modern" };
