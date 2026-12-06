import { createSign } from "crypto";

export function make(name) {
  return createSign(name);
}

export const other = (checksum, file) => checksum.verify("sha512", file);
