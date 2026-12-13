import { privateEncrypt } from "crypto";

export const sealed = (key, data) => privateEncrypt(key, data);
