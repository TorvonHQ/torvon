import * as tls from "node:tls";
import https from "node:https";

export const client = tls.connect(443, "example.test");
export const server = https.createServer({ minVersion: "TLSv1.2" });
export const legacy = tls.createSecureContext({ minVersion: "TLSv1" });
