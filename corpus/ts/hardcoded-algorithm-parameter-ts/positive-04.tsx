import { generateKeyPairSync } from "crypto";

export const Make = () => <b onClick={() => generateKeyPairSync("x-vendor", { publicExponent: 3 })}>make</b>;
