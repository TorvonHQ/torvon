import { createECDH } from "crypto";

export const Help = () => <p>Call createECDH("secp256k1") to start.</p>;
export const keep = createECDH;
