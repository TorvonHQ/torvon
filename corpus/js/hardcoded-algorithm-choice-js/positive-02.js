import { createCipheriv } from "crypto";

const ALG = "x-vendor-" + "cipher-2";
export const cipher = createCipheriv(ALG, key, iv);
