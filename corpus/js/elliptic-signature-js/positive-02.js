import { ec as EC, eddsa as EdDSA } from "elliptic";
export const sign = (key, hash) => key.sign(hash);
