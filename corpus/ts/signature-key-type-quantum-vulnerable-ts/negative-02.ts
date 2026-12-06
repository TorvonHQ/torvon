import * as crypto from "crypto";

export const signature = (data: Buffer, key: Buffer) => crypto.sign("RSA-SHA256", data, key);
