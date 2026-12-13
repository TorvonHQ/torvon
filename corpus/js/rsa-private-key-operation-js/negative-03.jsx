import { publicDecrypt } from "crypto";

export const Help = () => <p>Call publicDecrypt(key, data) to read.</p>;
export const keep = publicDecrypt;
