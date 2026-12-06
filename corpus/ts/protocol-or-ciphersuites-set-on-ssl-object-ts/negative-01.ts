import * as tls from "tls";

export const apply = (server: tls.Server, floor: tls.SecureVersion) => server.setSecureContext({ minVersion: floor });
