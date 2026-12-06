using System.Security.Cryptography;

public class Crypt
{
    public byte[] Seal(RSA rsa, byte[] data) => rsa.Encrypt(data, RSAEncryptionPadding.OaepSHA256);
}
