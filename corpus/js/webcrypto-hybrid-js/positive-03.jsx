export const Maker = () => <button onClick={() => crypto.subtle.generateKey({ name: "MLKEM768-P256" }, true, ["encapsulateBits"])}>new</button>;
