import { utils } from "ssh2";

export const keys = utils.generateKeyPairSync("ecdsa", { bits: 256 });
