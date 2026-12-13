import { x25519 } from "@noble/curves/ed25519.js";
import { secp256k1 } from "@noble/curves/secp256k1";

export const a = x25519.utils.randomSecretKey();
export const b = secp256k1.utils.randomPrivateKey();
