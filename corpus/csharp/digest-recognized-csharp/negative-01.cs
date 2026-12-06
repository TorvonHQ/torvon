using System.Security.Cryptography;

public class Notes
{
    // SHA256.Create() is what the old code used.
    public string Plain = "SHA256.HashData(data)";
    public string Verbatim = @"HashAlgorithmName.SHA512";
}
