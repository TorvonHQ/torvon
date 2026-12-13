import { secp256k1, schnorr } from "@noble/curves/secp256k1.js";
export const shared = (sk, pk) => secp256k1.getSharedSecret(sk, pk);
