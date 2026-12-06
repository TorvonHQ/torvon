import { createHmac } from "node:crypto";

export function make()          {
  return createHmac("sha3-256", key);
}
