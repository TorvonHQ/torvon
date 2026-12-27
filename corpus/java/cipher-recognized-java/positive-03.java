import javax.crypto.Cipher;

class Authenticated {
    void run() throws Exception {
        Cipher.getInstance("AES/GCM/NoPadding");
        Cipher.getInstance("ChaCha20-Poly1305");
    }
}
