const jose = require("node-jose");

module.exports = (key) => jose.JWE.createEncrypt({ format: "compact", fields: { alg: "RSA-OAEP" } }, key);
