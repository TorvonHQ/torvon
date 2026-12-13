import { ml_kem1024 } from "@noble/post-quantum/ml-kem.js";

export const Maker = () => <button onClick={() => ml_kem1024.keygen()}>new key</button>;
