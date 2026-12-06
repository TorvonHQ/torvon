import * as crypto from "crypto";

const NAME = "chacha20-poly1305";

export const decipher = (key, iv) => crypto.createDecipheriv(NAME, key, iv);
