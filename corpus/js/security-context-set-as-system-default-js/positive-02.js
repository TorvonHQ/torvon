import * as tls from "tls";

export function configure(ciphers) {
  tls.DEFAULT_CIPHERS = ciphers;
}
