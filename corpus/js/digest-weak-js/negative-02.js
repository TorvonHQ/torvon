import { createHash } from "crypto";

export const make = (algorithm) => createHash(algorithm);
