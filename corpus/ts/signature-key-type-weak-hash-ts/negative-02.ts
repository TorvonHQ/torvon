import * as crypto from "crypto";

export const signature = (data: Buffer, key: Buffer) => crypto.sign("RSA-SHA1", data, key);
