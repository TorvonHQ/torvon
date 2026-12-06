import { generateKeyPairSync } from "crypto";

export const Help = () => <p>Call generateKeyPairSync("rsa") to make a key.</p>;
export const keep = generateKeyPairSync;
