import { generateKeyPairSync } from "crypto";

export const pair = generateKeyPairSync("ec", { namedCurve: "P-256" });
