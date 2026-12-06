import * as crypto from "node:crypto";

const BITS = 1024;

export const dh = crypto.createDiffieHellman(BITS, 2);
