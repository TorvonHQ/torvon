import { diffieHellman } from "crypto";

export const Help = () => <p>Call diffieHellman({"{ privateKey, publicKey }"}) to agree.</p>;
export const keep = diffieHellman;
