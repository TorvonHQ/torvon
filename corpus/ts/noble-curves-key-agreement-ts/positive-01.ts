import { x25519 } from "@noble/curves/ed25519.js";

export const shared = (sk, pk) => x25519.getSharedSecret(sk, pk);
