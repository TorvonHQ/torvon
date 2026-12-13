import { p256 } from "@noble/curves/nist.js";
import { ed25519 } from "@noble/curves/ed25519";

export const check = (sig, msg, pk) => p256.verify(sig, msg, pk) && ed25519.verify(sig, msg, pk);
