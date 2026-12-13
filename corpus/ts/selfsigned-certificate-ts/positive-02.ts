import selfsigned from "selfsigned";
export const pems = () => selfsigned.generate(null, { keyType: "ec", curve: "P-256" });
