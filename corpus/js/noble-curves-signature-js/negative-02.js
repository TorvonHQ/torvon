import { secp256k1, schnorr } from "@noble/curves/secp256k1.js";
export function local(msg, sk) {
  const p256 = makeLocal();
  return p256.sign(msg, sk);
}
export const keys = secp256k1.getPublicKey;
