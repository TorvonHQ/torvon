import sodium from "libsodium-wrappers";

await sodium.ready;
export const View = () => <button onClick={() => sodium.crypto_sign_keypair()}>run</button>;
