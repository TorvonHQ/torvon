import * as crypto from "node:crypto";
import { createHash } from "node:crypto";
const nodeCrypto = require("crypto");
let renamed = createHash;
renamed = createHash;

export const star = crypto.createHash("md5");
export const named = createHash("sha1");
export const required = nodeCrypto.createHash("md5");
export const reassigned = renamed("md5");
