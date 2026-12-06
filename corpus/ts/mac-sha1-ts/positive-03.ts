import { createHmac } from "node:crypto";

export function make(): unknown {
  return createHmac("sha1", key);
}
