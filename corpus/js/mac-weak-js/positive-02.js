import * as crypto from "crypto";

const NAME = "md4";

export const make = () => crypto.createHmac(NAME, key);
