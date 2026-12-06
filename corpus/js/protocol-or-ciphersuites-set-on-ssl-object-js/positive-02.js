import * as tls from "tls";

const server = tls.createServer({});
server.addContext("example.org", { ciphers: "HIGH" });
