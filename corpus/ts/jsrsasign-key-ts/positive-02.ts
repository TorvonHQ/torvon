const rs = require("jsrsasign");

module.exports = rs.KEYUTIL.generateKeypair("EC", "secp256r1");
