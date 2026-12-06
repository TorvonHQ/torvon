import { createCipheriv } from "crypto";

export const cipher = (key, iv) => createCipheriv("des-ede3-cbc", key, iv);
