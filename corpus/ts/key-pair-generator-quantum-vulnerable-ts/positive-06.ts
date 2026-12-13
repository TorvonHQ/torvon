const crypto = require("crypto");

module.exports = () => crypto.generateKeyPairSync("dh", { primeLength: 2048 });
