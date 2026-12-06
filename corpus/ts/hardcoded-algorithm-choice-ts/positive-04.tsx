import { createSign } from "crypto";

export const Sign = () => <b onClick={() => createSign("x-vendor-sign")}>sign</b>;
