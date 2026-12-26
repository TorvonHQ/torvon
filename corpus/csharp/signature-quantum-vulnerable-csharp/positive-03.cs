using System.Security.Cryptography;

class Padded
{
    void Sign(RSA rsa, byte[] data)
    {
        rsa.SignData(data, HashAlgorithmName.SHA256, RSASignaturePadding.Pss);
    }
}
