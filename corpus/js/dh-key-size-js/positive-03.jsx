import { createDiffieHellman } from "crypto";

export const Maker = () => <button onClick={() => createDiffieHellman(3072)}>new</button>;
