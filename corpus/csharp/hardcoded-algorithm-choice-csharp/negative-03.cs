using System.Security.Cryptography;

public class Notes
{
    public string Plain = "HashAlgorithm.Create(\"SHA256\")";
    public string Verbatim = @"CryptoConfig.CreateFromName(""RSA"")";
    public string Interpolated(string x) => $"{x} calls SymmetricAlgorithm.Create";
}
