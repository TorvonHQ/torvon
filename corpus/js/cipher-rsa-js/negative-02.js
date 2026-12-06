import { publicEncrypt } from "crypto";

export const keep = publicEncrypt;
export const table = { publicEncrypt: true, publicDecrypt: false };
