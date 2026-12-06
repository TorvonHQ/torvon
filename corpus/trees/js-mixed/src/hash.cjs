const { createHash } = require("crypto");

exports.fingerprint = (data) => createHash("md5").update(data).digest("hex");
