import * as openpgp from "openpgp";
export const key = (userIDs) => openpgp.generateKey({ userIDs, format: "armored" });
export const kind = { type: "rsa" };
