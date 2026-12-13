const { decapsulate } = require("crypto");

module.exports = (privateKey, ciphertext) => decapsulate(privateKey, ciphertext);
