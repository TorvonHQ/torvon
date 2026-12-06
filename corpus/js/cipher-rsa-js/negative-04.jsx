import { publicEncrypt } from "crypto";

export const Help = () => <p>Call publicEncrypt(key, data) to seal.</p>;
export const keep = publicEncrypt;
