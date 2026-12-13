import { CompactEncrypt } from "jose";

export const Seal = ({ data, keyObject }) => <button onClick={() => new CompactEncrypt(data).setProtectedHeader({ alg: "ECDH-ES+A128KW", enc: "A128GCM" }).encrypt(keyObject)}>seal</button>;
