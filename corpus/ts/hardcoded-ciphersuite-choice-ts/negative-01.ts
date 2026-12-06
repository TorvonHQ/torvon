import * as tls from "tls";

export const make = (list: string) => tls.createServer({ ciphers: list });
