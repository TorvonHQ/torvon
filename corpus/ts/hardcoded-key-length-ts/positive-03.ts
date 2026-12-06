import * as crypto from "crypto";

const BITS = 2048;
crypto.generateKeyPairSync("rsa", { modulusLength: BITS });
