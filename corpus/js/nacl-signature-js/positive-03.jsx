import nacl from "tweetnacl";
export const View = () => <button onClick={() => nacl.sign.keyPair()}>run</button>;
