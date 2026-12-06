const crypto = require("crypto");

module.exports = () => crypto.generateKeyPairSync("rsa-pss", { modulusLength: 4096 });
