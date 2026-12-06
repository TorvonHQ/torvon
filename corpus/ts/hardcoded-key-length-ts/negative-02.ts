import { generateKeyPair } from "crypto";

export const reference = generateKeyPair;
service.init({ modulusLength: 2048 });
