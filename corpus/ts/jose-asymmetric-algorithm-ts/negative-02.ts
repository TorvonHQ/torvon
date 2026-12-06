import { importSPKI } from "jose";

// jose.importSPKI(spki, "RS256");
/* jose.importPKCS8(pem, "ES256"); */
const note = 'jose.importSPKI(spki, "RS256")';
const text = `jose.generateKeyPair("PS256")`;
export const keep = importSPKI;
