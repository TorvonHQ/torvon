import { publicEncrypt } from "crypto";

export const seal = (key, data) => publicEncrypt(key, data);
