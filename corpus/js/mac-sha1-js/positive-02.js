import * as crypto from "crypto";

const NAME = "SHA1";

export const make = () => crypto.createHmac(NAME, key);
