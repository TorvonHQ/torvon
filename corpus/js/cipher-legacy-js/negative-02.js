import { createCipheriv } from "crypto";

export function make(name, key, iv) {
  return createCipheriv(name, key, iv);
}
