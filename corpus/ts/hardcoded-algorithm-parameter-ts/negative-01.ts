import { generateKeyPairSync } from "crypto";

export const make = (exponent: number) => generateKeyPairSync("x-vendor", { publicExponent: exponent });
