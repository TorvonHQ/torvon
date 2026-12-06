import { createHash } from "crypto";

export const Tag = ({ id }: { id: string }) => <i onClick={() => createHash("md5").update(id)}>{id}</i>;
