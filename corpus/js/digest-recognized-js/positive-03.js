import { createHash } from "node:crypto";

export function make()          {
  return createHash("sha3-256");
}
