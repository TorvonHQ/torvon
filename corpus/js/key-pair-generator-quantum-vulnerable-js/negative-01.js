import { generateKeyPairSync } from "crypto";

// generateKeyPairSync("rsa", { modulusLength: 2048 });
/* generateKeyPairSync("ec", { namedCurve: "P-256" }); */
const note = 'generateKeyPairSync("rsa")';
const text = `generateKeyPair("ed25519")`;
export const unused = generateKeyPairSync;
