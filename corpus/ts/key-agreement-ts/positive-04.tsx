import { createDiffieHellmanGroup } from "crypto";

export const Maker = () => <button onClick={() => createDiffieHellmanGroup("modp16")}>new</button>;
