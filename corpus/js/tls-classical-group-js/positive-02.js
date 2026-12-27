import tls from "node:tls";

export const server = tls.createServer({ "ecdhCurve": "secp384r1" });
