import { createECDH } from "crypto";

// generateKeyPairSync("ec", { namedCurve: "P-256" });
const note = 'namedCurve: "P-384"';
export const exchange = createECDH("secp256k1");
