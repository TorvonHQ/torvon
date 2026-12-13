import { x448 } from "@noble/curves/ed448.js";
export const View = () => <button onClick={() => x448.getSharedSecret(sk, pk)}>run</button>;
