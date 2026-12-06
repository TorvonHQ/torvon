import * as crypto from "crypto";

const NAME = "sha512";

export const make = () => crypto.createHmac(NAME, key);
