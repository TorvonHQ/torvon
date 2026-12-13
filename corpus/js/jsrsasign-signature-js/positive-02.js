const rs = require("jsrsasign");

const ALG = "SHA256withECDSA";
module.exports = new rs.KJUR.crypto.Signature({ alg: ALG, prov: "cryptojs/jsrsa" });
