import * as tls from "tls";

export const apply = (server, floor) => server.setSecureContext({ minVersion: floor });
