import * as tls from "tls";

export const make = (list) => tls.createServer({ ciphers: list });
