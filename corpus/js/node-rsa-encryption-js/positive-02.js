import NodeRSA from "node-rsa";
export const open = (key, sealed) => key.decrypt(sealed, "utf8");
