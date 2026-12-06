import { createHmac } from "node:crypto";

export function make(): unknown {
  return createHmac("sha3-256", key);
}
