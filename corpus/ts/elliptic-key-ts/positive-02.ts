const elliptic = require("elliptic");

const CURVE = "p256";
module.exports = new (require("elliptic").ec)(CURVE);
module.exports.ed = new elliptic.eddsa("ed25519");
