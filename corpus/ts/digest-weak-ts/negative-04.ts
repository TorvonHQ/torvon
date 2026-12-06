import { createHash } from "crypto";

export const table = { createHash: "md5" };
export type Weak = "md5" | "sha1";
