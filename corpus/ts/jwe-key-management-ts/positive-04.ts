import { importSPKI, importPKCS8 } from "jose";

export async function load(spki, pkcs8) {
  const pub = await importSPKI(spki, "ECDH-ES");
  const priv = await importPKCS8(pkcs8, "RSA1_5");
  return [pub, priv];
}
