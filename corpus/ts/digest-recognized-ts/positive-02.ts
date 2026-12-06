import * as crypto from "crypto";

const NAME = "sha512";

export const make = () => crypto.createHash(NAME);
