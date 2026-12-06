import { generateKeyPairSync } from "crypto";

export function make(kind) {
  return generateKeyPairSync(kind, {});
}
