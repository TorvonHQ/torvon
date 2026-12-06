import { createHmac } from "crypto";

export function make(name) {
  return createHmac(name, key);
}
