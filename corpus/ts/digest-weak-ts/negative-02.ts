import { createHash } from "crypto";

export const make = (algorithm: string) => createHash(algorithm);
