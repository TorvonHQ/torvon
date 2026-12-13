import { generateKeyPairSync } from "crypto";

export const pair = generateKeyPairSync("rsa", { modulusLength: 3072 });
export const other = generateKeyPairSync("ml-kem-2048");
