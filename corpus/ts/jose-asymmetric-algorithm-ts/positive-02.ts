import * as jose from "jose";

export const key = jose.importSPKI(spki, "ES384");
