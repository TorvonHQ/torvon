import { generateKeyPairSync } from "crypto";

export const Maker = () => <button onClick={() => generateKeyPairSync("ec", { namedCurve: "secp256k1" })}>new</button>;
