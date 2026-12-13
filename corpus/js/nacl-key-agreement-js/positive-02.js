const nacl = require("tweetnacl");

module.exports = (a, b) => nacl.scalarMult(a, b);
module.exports.seal = (m, n, pk, sk) => nacl.box(m, n, pk, sk);
