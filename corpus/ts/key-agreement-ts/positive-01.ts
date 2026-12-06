import { createDiffieHellmanGroup } from "crypto";

export const group = createDiffieHellmanGroup("modp14");
