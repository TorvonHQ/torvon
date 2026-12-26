// The code of issue #55 and the acceptance cases of spec 009. Never compiled.
using System.Security.Cryptography;

class Assets
{
    void Keys()
    {
        var a = RSA.Create(1024);
        var b = new AesGcm(key);
        var c = SHA1.Create();
    }

    void Sign(RSA rsa, ECDsa ecdsa, byte[] d)
    {
        rsa.SignData(d, HashAlgorithmName.SHA1, RSASignaturePadding.Pkcs1);
        rsa.SignData(d, HashAlgorithmName.SHA256, RSASignaturePadding.Pkcs1);
        rsa.SignData(d, HashAlgorithmName.SHA1, RSASignaturePadding.Pss);
        ecdsa.SignData(d, HashAlgorithmName.SHA256);
    }
}
