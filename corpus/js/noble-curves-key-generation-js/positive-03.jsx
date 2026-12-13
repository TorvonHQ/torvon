import { bls12_381 } from "@noble/curves/bls12-381.js";
export const View = () => <button onClick={() => bls12_381.utils.randomSecretKey()}>run</button>;
