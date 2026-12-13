import NodeRSA from "node-rsa";
const key = new NodeRSA({ b: 2048 });
export const sign = (data) => key.sign(data, "base64");
