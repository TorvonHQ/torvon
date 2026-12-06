using System.Security.Cryptography;

public class Notes
{
    // rsa.SignData(data, HashAlgorithmName.SHA1, padding) was replaced by SHA-256.
    public string Plain = "rsa.SignData(data, HashAlgorithmName.SHA1)";
    public string Verbatim = @"key.VerifyData(data, signature, HashAlgorithmName.MD5)";
}
