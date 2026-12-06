import * as crypto from "crypto";

export const shared = (privateKey: crypto.KeyObject, publicKey: crypto.KeyObject) =>
  crypto.diffieHellman({ privateKey, publicKey });
