import { secp256k1, schnorr } from "@noble/curves/secp256k1.js";
export const sign = (msg, sk) => secp256k1.sign(msg, sk);
export const sign2 = (msg, sk) => schnorr.sign(msg, sk);
