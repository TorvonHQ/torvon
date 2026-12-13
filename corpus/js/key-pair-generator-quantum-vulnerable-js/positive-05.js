import { generateKeyPairSync } from "node:crypto";

export const pair = generateKeyPairSync("x25519");
