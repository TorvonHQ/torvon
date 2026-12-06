// crypto.subtle.generateKey({ name: "RSA-OAEP", modulusLength: 2048 }, true, []);
/* subtle.generateKey({ name: "ECDSA", namedCurve: "P-256" }, true, []); */
const note = 'subtle.generateKey({ name: "RSA-PSS" })';
const text = `subtle.sign({ name: "ECDSA" })`;
export const unused = crypto.subtle;
