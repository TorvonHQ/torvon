import * as crypto from "crypto";

export const signature = (data, key) => crypto.sign("RSA-SHA1", data, key);
