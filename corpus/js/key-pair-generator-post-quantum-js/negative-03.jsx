import { generateKeyPairSync } from "crypto";

export const Help = () => <p>Call generateKeyPairSync("ml-kem-768") for a new key.</p>;
export const keep = generateKeyPairSync;
