import forge from "node-forge";
export const View = () => <button onClick={() => keys.publicKey.verify(digest, signature)}>run</button>;
