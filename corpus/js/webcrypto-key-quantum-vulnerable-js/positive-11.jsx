export const Maker = () => <button onClick={() => crypto.subtle.generateKey("Ed25519", true, ["sign"])}>new</button>;
