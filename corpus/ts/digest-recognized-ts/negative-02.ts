import { createHash } from "crypto";

export function make(name: string) {
  return createHash(name);
}
