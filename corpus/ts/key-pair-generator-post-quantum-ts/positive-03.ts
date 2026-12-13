import { generateKeyPairSync } from "crypto";

const KIND = "slh-dsa-shake-256f";

export const pair = generateKeyPairSync(KIND);
