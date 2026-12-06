import { createHash } from "crypto";

export function Badge({ id }: { id: string }) {
  return <span onClick={() => createHash("sha1").update(id)}>{id}</span>;
}
