import { createServer } from "net";

const tls = { connect: () => 1 };
export const server = createServer();
export const client = options.connect();
