import { generateKeyPair } from "./hybrid";

export const pair = generateKeyPair("ml-kem-768");

const table = { rsa: 1, ec: 2 };
