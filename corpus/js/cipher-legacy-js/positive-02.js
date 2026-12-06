import * as crypto from "crypto";

const NAME = "rc4";

export const decipher = (key) => crypto.createDecipheriv(NAME, key, null);
