import * as tls from "tls";

export const context = tls.createSecureContext({ minVersion: "TLSv1.2" });
