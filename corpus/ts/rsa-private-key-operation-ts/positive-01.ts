import { privateEncrypt, publicDecrypt } from "crypto";

export const back = (key: string, data: Buffer) => publicDecrypt(key, privateEncrypt(key, data));
