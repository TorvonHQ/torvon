import * as crypto from "crypto";

crypto.createCipheriv("aes-256-gcm", key, iv);
crypto.createCipheriv("chacha20", key, iv);
