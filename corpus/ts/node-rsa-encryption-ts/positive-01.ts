import NodeRSA from "node-rsa";
const key = new NodeRSA({ b: 2048 });
export const seal = (data) => key.encrypt(data, "base64");
