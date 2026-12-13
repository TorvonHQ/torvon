import sodium from "libsodium-wrappers";

await sodium.ready;
export const View = () => <button onClick={() => sodium.crypto_kem_keypair()}>run</button>;
