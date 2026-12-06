import * as crypto from "crypto";

export const signature = (data: Buffer, key: Buffer) => crypto.sign("sha1", data, key);
