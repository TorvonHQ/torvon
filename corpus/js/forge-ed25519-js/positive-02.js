const forge = require("node-forge");

module.exports = (message, privateKey) => forge.pki.ed25519.sign({ message, encoding: "utf8", privateKey });
