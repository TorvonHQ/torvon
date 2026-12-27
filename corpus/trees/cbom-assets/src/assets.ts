// The TypeScript twin of assets.js.
import * as crypto from "crypto";

crypto.createCipheriv("aes-256-gcm", key, iv);
crypto.generateKeyPairSync("rsa", { modulusLength: 1024 });
crypto.createHash("sha1");
crypto.createSign("RSA-SHA1");

export async function web(data: Uint8Array): Promise<void> {
  await crypto.subtle.encrypt({ name: "AES-GCM", iv: nonce }, key, data);
}
