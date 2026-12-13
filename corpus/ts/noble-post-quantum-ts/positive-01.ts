import { ml_kem768 } from "@noble/post-quantum/ml-kem.js";

export function share() {
  const { publicKey } = ml_kem768.keygen();
  return ml_kem768.encapsulate(publicKey);
}
