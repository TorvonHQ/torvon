import tls from "node:tls";

// tls.createServer({ ecdhCurve: "X25519MLKEM768:X25519" });
export const hint = "ecdhCurve: X25519MLKEM768:X25519";
export const server = tls.createServer({});
