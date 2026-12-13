const sodium = require("libsodium-wrappers-sumo");

module.exports = (m, sk) => sodium.crypto_sign_detached(m, sk);
