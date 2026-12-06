import * as tls from "tls";

export const make = (floor) => tls.connect({ port: 443, minVersion: floor });
