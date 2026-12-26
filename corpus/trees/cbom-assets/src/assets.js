// The code of issue #55 and the acceptance cases of spec 009.
const crypto = require("crypto");

crypto.createCipheriv("aes-256-gcm", key, iv);
crypto.generateKeyPairSync("rsa", { modulusLength: 1024 });
crypto.createHash("sha1");
crypto.createSign("RSA-SHA1");

async function web(data) {
  await crypto.subtle.encrypt({ name: "AES-GCM", iv: nonce }, key, data);
}
