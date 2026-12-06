import * as crypto from "crypto";

const NAME = "chacha20-poly1305";

export const decipher = (key: Buffer, iv: Buffer) => crypto.createDecipheriv(NAME, key, iv);
