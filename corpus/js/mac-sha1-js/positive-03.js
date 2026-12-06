import { createHmac } from "node:crypto";

export function make()          {
  return createHmac("sha1", key);
}
