const RSA = require("node-rsa");

module.exports = (pem) => new RSA(pem, "pkcs8-private");
