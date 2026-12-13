const { generateKey } = require("openpgp");

module.exports = (userIDs) => generateKey({ type: "ecc", curve: "curve25519", userIDs });
