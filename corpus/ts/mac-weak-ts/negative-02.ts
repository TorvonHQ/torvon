import { createHmac } from "crypto";

export function make(name: string) {
  return createHmac(name, key);
}
