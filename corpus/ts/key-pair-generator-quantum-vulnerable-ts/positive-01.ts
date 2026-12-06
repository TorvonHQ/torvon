import { generateKeyPairSync } from "crypto";

export const pair = generateKeyPairSync("ec", { namedCurve: "secp384r1" });
