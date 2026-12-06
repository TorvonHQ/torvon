import { createCipheriv } from "crypto";

export const Help = () => <p>Call createCipheriv("des", key, iv) to seal.</p>;
export const keep = createCipheriv;
