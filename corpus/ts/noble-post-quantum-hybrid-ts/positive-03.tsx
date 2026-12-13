import { ml_kem1024_p384 } from "@noble/post-quantum/hybrid.js";

export const Maker = () => <button onClick={() => ml_kem1024_p384.keygen()}>new key</button>;
