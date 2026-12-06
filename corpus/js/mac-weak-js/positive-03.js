import { createHmac } from "node:crypto";

export function make()          {
  return createHmac("MD5", key);
}
