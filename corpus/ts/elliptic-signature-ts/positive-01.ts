import { ec as EC, eddsa as EdDSA } from "elliptic";
const ec = new EC("secp256k1");
export const sign = (hash, secret) => ec.keyFromPrivate(secret).sign(hash);
export const check = (key, hash, sig) => key.verify(hash, sig);
