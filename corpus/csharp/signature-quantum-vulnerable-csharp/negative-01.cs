using System.Security.Cryptography;

public class Notes
{
    // rsa.SignData(data, HashAlgorithmName.SHA256, padding) was removed with the key.
    public string Plain = "rsa.SignData(data, HashAlgorithmName.SHA256)";
    public string Verbatim = @"key.VerifyData(data, signature, HashAlgorithmName.SHA384)";
}
