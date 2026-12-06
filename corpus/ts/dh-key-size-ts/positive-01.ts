import { createDiffieHellman } from "crypto";

export const dh = createDiffieHellman(2048);
