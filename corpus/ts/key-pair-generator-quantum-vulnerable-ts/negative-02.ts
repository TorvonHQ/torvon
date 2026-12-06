import { generateKeyPairSync } from "crypto";

export function make(kind: "rsa" | "ec") {
  return generateKeyPairSync(kind, {});
}
