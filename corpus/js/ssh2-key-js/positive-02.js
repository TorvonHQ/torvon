const { utils } = require("ssh2");

utils.generateKeyPair("ecdsa", { bits: 384 }, (err, keys) => {
  if (err) throw err;
});
