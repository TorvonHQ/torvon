import { CompactEncrypt, jwtDecrypt } from "jose";

export async function seal(data, secret, token) {
  await new CompactEncrypt(data).setProtectedHeader({ alg: "dir", enc: "A256GCM" }).encrypt(secret);
  await new CompactEncrypt(data).setProtectedHeader({ alg: "A256KW", enc: "A128CBC-HS256" }).encrypt(secret);
  await new CompactEncrypt(data).setProtectedHeader({ alg: "PBES2-HS256+A128KW", enc: "A192GCM" }).encrypt(secret);
  return jwtDecrypt(token, secret, { keyManagementAlgorithms: ["A256GCMKW"] });
}
