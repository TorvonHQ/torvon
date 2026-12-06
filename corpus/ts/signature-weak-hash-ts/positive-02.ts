import * as crypto from "crypto";

const NAME = "md5WithRSAEncryption";

export const verifier = crypto.createVerify(NAME);
