import { importSPKI } from "jose";

export const Help = () => <p>Call importSPKI(spki, "RS256") to load a key.</p>;
export const keep = importSPKI;
