import { secp256k1, schnorr } from "@noble/curves/secp256k1.js";
import { x25519 } from "other-x25519";

export const shared = (sk, pk) => x25519.getSharedSecret(sk, pk);
