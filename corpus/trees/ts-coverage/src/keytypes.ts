import { generateKeyPairSync } from "node:crypto";

export const pss = generateKeyPairSync("rsa-pss", { modulusLength: 3072 });
export const ed = generateKeyPairSync("ed25519");
export const x = generateKeyPairSync("x25519");
export const dsa = generateKeyPairSync("dsa", { modulusLength: 2048 });
export const dh = generateKeyPairSync("dh", { primeLength: 2048 });
