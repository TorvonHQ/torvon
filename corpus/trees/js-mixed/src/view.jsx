import { createHash } from "crypto";

export function Badge({ id }) {
  return <span onClick={() => createHash("sha1").update(id)}>{id}</span>;
}
