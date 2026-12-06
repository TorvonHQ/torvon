import * as crypto from "crypto";

export const signature = (data: Buffer, key: Buffer) => crypto.sign("sha512", data, key);
