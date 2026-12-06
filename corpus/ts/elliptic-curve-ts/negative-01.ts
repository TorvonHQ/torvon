import { createECDH } from "crypto";

// createECDH("secp256k1");
/* generateKeyPairSync("ec", { namedCurve: "P-256" }); */
const note = 'createECDH("prime256v1")';
const text = `namedCurve: "P-384"`;
export const unused = createECDH;
