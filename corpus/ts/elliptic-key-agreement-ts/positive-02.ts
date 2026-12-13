const elliptic = require("elliptic");

module.exports = (key, peer) => key.derive(peer).toString(16);
