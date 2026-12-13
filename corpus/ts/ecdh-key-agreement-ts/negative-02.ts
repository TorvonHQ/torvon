import { createECDH } from "crypto";

export function make(curve: string) {
  return createECDH(curve);
}
