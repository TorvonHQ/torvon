import * as crypto from "crypto";

export function Button() {
  return <button onClick={() => crypto.generateKeyPair("rsa", { modulusLength: 1024 }, () => {})}>go</button>;
}
