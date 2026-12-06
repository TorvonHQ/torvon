import { importSPKI } from "jose";

export const Load = () => <button onClick={() => importSPKI(spki, "EdDSA")}>load</button>;
