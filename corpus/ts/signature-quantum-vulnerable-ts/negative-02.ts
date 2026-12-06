import { createSign } from "crypto";

export function make(name: string) {
  return createSign(name);
}

export const other = (checksum: any, file: Buffer) => checksum.verify("sha512", file);
