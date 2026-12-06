import { generateKeyPair } from "crypto";

export const options = { modulusLength: 2048 };
export const fixed = { modulusLength: 4096 };
export const reference = generateKeyPair;
