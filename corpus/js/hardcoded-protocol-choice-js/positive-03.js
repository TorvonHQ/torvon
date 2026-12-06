import * as tls from "tls";

const FLOOR = "TLSv1.3";
export const context = tls.createSecureContext({ minVersion: FLOOR });
