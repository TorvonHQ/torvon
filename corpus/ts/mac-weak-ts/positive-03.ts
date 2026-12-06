import { createHmac } from "node:crypto";

export function make(): unknown {
  return createHmac("MD5", key);
}
