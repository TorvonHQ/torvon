import { createHash } from "crypto";

export function make(name) {
  return createHash(name);
}
