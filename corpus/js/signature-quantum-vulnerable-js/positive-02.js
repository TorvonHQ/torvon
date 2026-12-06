import * as crypto from "crypto";

const NAME = "SHA384";

export const verifier = crypto.createVerify(NAME);
