import * as openpgp from "openpgp";

export const key = (userIDs) => openpgp.generateKey({ type: "ecc", curve: "curve25519", userIDs });
