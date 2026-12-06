import * as crypto from "crypto";

export const signature = (data, key) => crypto.sign("sha1", data, key);
