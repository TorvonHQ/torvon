import { generateKeyPairSync } from "crypto";

export const pair = generateKeyPairSync("rsa", { modulusLength: 2048 });
