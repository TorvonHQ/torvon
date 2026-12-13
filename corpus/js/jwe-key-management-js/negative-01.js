import { CompactEncrypt } from "jose";

// jose: new CompactEncrypt(data).setProtectedHeader({ alg: "RSA-OAEP-256", enc: "A256GCM" });
/* jwe header { alg: "ECDH-ES" } */
const note = "jwe alg RSA-OAEP";
export const unused = CompactEncrypt;
