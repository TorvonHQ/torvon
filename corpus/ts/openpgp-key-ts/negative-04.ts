// The library is not imported in this file.
export const key = (userIDs) => openpgp.generateKey({ type: "rsa", userIDs });
