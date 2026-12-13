import { importJWK, importX509 } from "jose";

const SUFFIX = "-256";

export async function load(jwk, pem) {
  const a = await importJWK(jwk, "RSA-OAEP" + SUFFIX);
  const b = await importX509(pem, "ECDH-ES");
  const header = { alg: ("ECDH-ES+A192KW"), enc: "A192GCM" };
  return [a, b, header];
}
