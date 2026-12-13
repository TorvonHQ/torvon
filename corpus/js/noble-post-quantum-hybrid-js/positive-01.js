import { ml_kem768_x25519 } from "@noble/post-quantum/hybrid.js";

export const share = (publicKey) => ml_kem768_x25519.encapsulate(publicKey);
