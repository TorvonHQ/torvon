import { secp256k1, schnorr } from "@noble/curves/secp256k1.js";
export const View = () => <button onClick={() => secp256k1.sign(msg, sk)}>run</button>;
