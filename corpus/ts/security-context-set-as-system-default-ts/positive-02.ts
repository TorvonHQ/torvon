import * as tls from "tls";

export function configure(ciphers: string) {
  tls.DEFAULT_CIPHERS = ciphers;
}
