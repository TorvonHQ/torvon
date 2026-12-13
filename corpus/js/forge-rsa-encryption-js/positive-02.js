import forge from "node-forge";
export const open = (keys, sealed) => keys.privateKey.decrypt(sealed);
