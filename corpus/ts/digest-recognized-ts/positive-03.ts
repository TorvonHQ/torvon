import { createHash } from "node:crypto";

export function make(): unknown {
  return createHash("sha3-256");
}
