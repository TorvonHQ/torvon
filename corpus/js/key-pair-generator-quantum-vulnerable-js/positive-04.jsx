import { generateKeyPairSync } from "crypto";

export const Maker = () => <button onClick={() => generateKeyPairSync("dsa", { modulusLength: 2048 })}>new key</button>;
