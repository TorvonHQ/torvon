import forge from "node-forge";
export const View = () => <button onClick={() => forge.pki.ed25519.generateKeyPair()}>run</button>;
