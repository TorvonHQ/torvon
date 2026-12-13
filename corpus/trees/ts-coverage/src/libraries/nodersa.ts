import NodeRSA from "node-rsa";

export const key = new NodeRSA({ b: 2048 });
export const sign = (data) => key.sign(data);
export const seal = (data) => key.encrypt(data);
