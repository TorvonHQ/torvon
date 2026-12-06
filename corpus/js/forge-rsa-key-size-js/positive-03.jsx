import forge from "node-forge";

export const Make = () => <button onClick={() => forge.pki.rsa.generateKeyPair({ bits: 4096 })}>new</button>;
