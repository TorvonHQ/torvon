import * as crypto from "crypto";

const CURVE = "prime256v1";

export function exchange() {
  return crypto.createECDH(CURVE);
}
