import * as openpgp from "openpgp";
export const key = (userIDs) => openpgp.generateKey({ type: "rsa", rsaBits: 4096, userIDs });
