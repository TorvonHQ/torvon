import { ml_kem768 } from "some-other-kem";
import { ml_dsa65 } from "@noble/post-quantum/ml-dsa.js";

export const keys = ml_kem768.keygen();
export function local() {
  const ml_dsa87 = makeFake();
  return [ml_dsa87.sign(msg, key), ml_dsa65];
}
