import { generateKeyPairSync } from "crypto";

export const Maker = () => <button onClick={() => generateKeyPairSync("ml-kem-1024")}>new key</button>;
