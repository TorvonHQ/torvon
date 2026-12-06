using System.Security.Cryptography;

public class Signer
{
    public byte[] Sign(RSA rsa, byte[] data, HashAlgorithmName name) =>
        rsa.SignData(data, name, RSASignaturePadding.Pss);

    public byte[] Strong(RSA rsa, byte[] data) =>
        rsa.SignData(data, HashAlgorithmName.SHA256, RSASignaturePadding.Pss);
}
