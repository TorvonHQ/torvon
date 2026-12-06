import * as tls from "tls";

const server = tls.createServer({});
server.setSecureContext({ minVersion: "TLSv1.2" });
