import * as tls from "tls";

export const settings = { DEFAULT_MIN_VERSION: 1 };
settings.DEFAULT_MIN_VERSION = 2;
export const reference = tls.connect;
