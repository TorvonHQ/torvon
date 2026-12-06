import { generateKeyPair } from "crypto";

export const reference = generateKeyPair;
service.configure({ publicExponent: 3 });
