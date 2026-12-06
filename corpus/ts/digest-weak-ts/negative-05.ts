import { createHash } from "crypto";

let name = "md5";
name = pick();
export const h = createHash(name);
