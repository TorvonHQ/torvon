import { generateKeyPairSync } from "crypto";

export function makeServerKey() {
  return generateKeyPairSync("rsa", { modulusLength: 1024 });
}
