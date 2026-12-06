import { createECDH } from "crypto";

export const ecdh = createECDH("secp256k1");
