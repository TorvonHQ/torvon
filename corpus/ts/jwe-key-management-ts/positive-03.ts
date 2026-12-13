import { jwtDecrypt } from "jose";

export async function open(token, key) {
  return jwtDecrypt(token, key, { keyManagementAlgorithms: ["RSA-OAEP", "ECDH-ES"] });
}
