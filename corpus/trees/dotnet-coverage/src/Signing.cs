using System.Security.Cryptography;

namespace Shop;

public class Signing
{
    public byte[] Sign(RSA rsa, byte[] data) =>
        rsa.SignData(data, HashAlgorithmName.SHA256, RSASignaturePadding.Pss);

    public byte[] SignWeak(RSA rsa, byte[] data) =>
        rsa.SignData(data, HashAlgorithmName.SHA1, RSASignaturePadding.Pkcs1);

    public byte[] Seal(RSA rsa, byte[] data) => rsa.Encrypt(data, RSAEncryptionPadding.OaepSHA256);
}
