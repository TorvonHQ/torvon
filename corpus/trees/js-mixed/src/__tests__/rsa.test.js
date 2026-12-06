import { generateKeyPairSync } from "crypto";

export const fixture = generateKeyPairSync("rsa", { modulusLength: 2048 });
