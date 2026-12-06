import { privateEncrypt, publicDecrypt } from "crypto";

export const back = (key, data) => publicDecrypt(key, privateEncrypt(key, data));
