import { publicEncrypt } from "crypto";

export const seal = (key: string, data: Buffer) => publicEncrypt(key, data);
