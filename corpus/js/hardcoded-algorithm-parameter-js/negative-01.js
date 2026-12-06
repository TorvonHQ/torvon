import { generateKeyPairSync } from "crypto";

export const make = (exponent) => generateKeyPairSync("x-vendor", { publicExponent: exponent });
