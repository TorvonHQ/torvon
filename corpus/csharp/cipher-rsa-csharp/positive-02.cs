using System.Security.Cryptography;

public class Crypt
{
    public byte[] Open(RSA rsa, byte[] data) => rsa.Decrypt(data, RSAEncryptionPadding.Pkcs1);
}
