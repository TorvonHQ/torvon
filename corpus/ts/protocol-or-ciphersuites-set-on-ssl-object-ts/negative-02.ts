import * as tls from "tls";

export const apply = (server: tls.Server, options: tls.SecureContextOptions) => server.setSecureContext(options);
