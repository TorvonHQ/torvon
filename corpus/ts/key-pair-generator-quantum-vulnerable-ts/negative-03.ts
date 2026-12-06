import { generateKeyPair } from "./hybrid";

export const pair = generateKeyPair("ml-kem-768");
type KeyKind = "rsa";
const table = { rsa: 1, ec: 2 };
