import NodeRSA from "node-rsa";
export const View = () => <button onClick={() => new NodeRSA({ b: 3072 })}>run</button>;
