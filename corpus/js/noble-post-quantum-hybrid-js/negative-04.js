import { ml_kem768_x25519 } from "some-other-kem";
import { ml_dsa65 } from "@noble/post-quantum/ml-dsa.js";

export const keys = ml_kem768_x25519.keygen();
export const signer = ml_dsa65;
