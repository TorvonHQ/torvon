const nacl = require("tweetnacl");

module.exports = (m, sk) => nacl.sign.detached(m, sk);
module.exports.seed = (seed) => nacl.sign.keyPair.fromSeed(seed);
