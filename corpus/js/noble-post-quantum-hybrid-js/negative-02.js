import { ml_kem768 } from "@noble/post-quantum/ml-kem.js";

export const keys = ml_kem768.keygen();
