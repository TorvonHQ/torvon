import { createCipheriv } from "crypto";

export const cipher = createCipheriv("x-vendor-cipher-1", key, iv);
