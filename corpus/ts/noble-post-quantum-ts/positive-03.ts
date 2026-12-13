const { slh_dsa_shake_192s } = require("@noble/post-quantum/slh-dsa.js");

module.exports = (sig, msg, publicKey) => slh_dsa_shake_192s.verify(sig, msg, publicKey);
