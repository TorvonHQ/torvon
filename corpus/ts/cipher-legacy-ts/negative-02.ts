import { createCipheriv } from "crypto";

export function make(name: string, key: Buffer, iv: Buffer) {
  return createCipheriv(name, key, iv);
}
