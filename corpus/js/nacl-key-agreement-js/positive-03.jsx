import nacl from "tweetnacl";
export const View = () => <button onClick={() => nacl.box.keyPair()}>run</button>;
