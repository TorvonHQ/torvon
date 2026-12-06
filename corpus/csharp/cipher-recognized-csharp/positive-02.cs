using System.Security.Cryptography;

public class Crypt
{
    public AesGcm Gcm(byte[] key) => new AesGcm(key, 16);

    public ChaCha20Poly1305 Chacha(byte[] key) => new ChaCha20Poly1305(key);
}
