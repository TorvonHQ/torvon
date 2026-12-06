import { createDiffieHellman } from "crypto";

export const Help = () => <p>Call createDiffieHellman(2048) to start.</p>;
export const keep = createDiffieHellman;
