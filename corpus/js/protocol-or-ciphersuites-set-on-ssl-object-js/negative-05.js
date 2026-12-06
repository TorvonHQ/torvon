import * as tls from "tls";

export const reference = tls.createServer;
export const options = { minVersion: "TLSv1.2" };
