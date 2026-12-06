import { generateKeyPairSync } from "crypto";

export function make(runtimeBits) {
  return generateKeyPairSync("rsa", { modulusLength: runtimeBits });
}
