import NodeRSA from "node-rsa";
export const check = (key, data, sig) => key.verify(data, sig);
