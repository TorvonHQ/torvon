import { createECDH } from "crypto";

export function make(curve) {
  return createECDH(curve);
}
