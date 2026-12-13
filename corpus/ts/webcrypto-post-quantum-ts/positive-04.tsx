export const Maker = () => <button onClick={() => crypto.subtle.generateKey({ name: "ML-DSA-87" }, true, ["sign"])}>new</button>;
