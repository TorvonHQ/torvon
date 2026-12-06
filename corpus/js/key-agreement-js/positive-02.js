import * as crypto from "crypto";

export const shared = (privateKey, publicKey) =>
  crypto.diffieHellman({ privateKey, publicKey });
