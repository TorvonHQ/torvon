import { randomBytes } from "node:crypto";
import { ml_kem768 } from "@noble/post-quantum/ml-kem.js";

export function share(pk, box) {
  const sealed = box.encapsulate(randomBytes(32));
  return [ml_kem768.encapsulate(pk), sealed];
}
