import * as tls from "tls";

export const apply = (server, options) => server.setSecureContext(options);
