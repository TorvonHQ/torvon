import tls from "node:tls";

export const server = tls.createServer({ ecdhCurve: "X25519MLKEM768:X25519" });
