import { generateKeyPair } from "crypto";

export const options = { publicExponent: 3 };
export const fixed = { saltLength: 20 };
export const reference = generateKeyPair;
