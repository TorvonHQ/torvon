import { ec as EC, eddsa as EdDSA } from "elliptic";

export const ec = new EC("secp256k1");
export const ed = new EdDSA("ed25519");
export const sign = (key, hash) => key.sign(hash);
export const shared = (mine, theirs) => mine.derive(theirs.getPublic());
