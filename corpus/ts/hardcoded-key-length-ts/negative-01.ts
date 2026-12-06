import { generateKeyPairSync } from "crypto";

export function make(runtimeBits: number) {
  return generateKeyPairSync("rsa", { modulusLength: runtimeBits });
}
