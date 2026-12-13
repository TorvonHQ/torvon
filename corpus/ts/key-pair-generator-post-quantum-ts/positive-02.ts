const crypto = require("crypto");

crypto.generateKeyPair("ml-dsa-65", (error, publicKey, privateKey) => {
  if (error) throw error;
});
