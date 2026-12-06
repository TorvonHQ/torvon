import * as crypto from "crypto";

export const signature = (data, key) => crypto.sign("RSA-SHA256", data, key);
