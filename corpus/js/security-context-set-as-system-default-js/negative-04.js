import * as tls from "tls";

export const reference = tls.connect;
export const defaults = { DEFAULT_MIN_VERSION: "TLSv1.2" };
