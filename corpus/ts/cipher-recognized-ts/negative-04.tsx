import { createCipheriv } from "crypto";

export const Help = () => <p>Call createCipheriv("aes-256-gcm", key, iv) to seal.</p>;
export const keep = createCipheriv;
