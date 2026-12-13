import { KEYUTIL, KJUR } from "jsrsasign";
export const View = () => <button onClick={() => KEYUTIL.generateKeypair("EC", "secp384r1")}>run</button>;
