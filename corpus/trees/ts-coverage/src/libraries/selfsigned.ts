import selfsigned from "selfsigned";

export const pems = (attrs) => selfsigned.generate(attrs, { keySize: 2048, days: 30 });
