import { KEYUTIL, KJUR } from "jsrsasign";
export const View = () => <button onClick={() => new KJUR.crypto.Signature({ alg: "SHA1withDSA" })}>run</button>;
