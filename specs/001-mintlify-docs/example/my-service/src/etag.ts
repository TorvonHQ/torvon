import { createHash } from "node:crypto";

/** Cache tag of a response body. */
export function etag(body: string): string {
  return createHash("md5").update(body).digest("hex");
}
