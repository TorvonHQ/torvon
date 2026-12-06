import type { generateKeyPair } from "crypto";

export interface KeyOptions {
  modulusLength: 2048;
}
export type Fixed = { modulusLength: 4096 };
