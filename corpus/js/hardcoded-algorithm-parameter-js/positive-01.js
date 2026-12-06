import { generateKeyPairSync } from "crypto";

export const pair = generateKeyPairSync("x-vendor", { publicExponent: 3 });
