import { secp256k1 } from "@noble/curves/secp256k1.js";
import { ed25519, x25519 } from "@noble/curves/ed25519.js";

export const sign = (msg, sk) => secp256k1.sign(msg, sk);
export const shared = (sk, pk) => x25519.getSharedSecret(sk, pk);
export const keys = ed25519.keygen();
