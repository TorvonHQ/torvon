import { utils } from "ssh2";
export const keys = utils.generateKeyPairSync("rsa", { bits: 2048 });
export const parsed = utils.parseKey(text);
