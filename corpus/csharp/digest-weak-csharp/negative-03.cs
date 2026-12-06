using System.Security.Cryptography;

public class Notes
{
    public string Plain = "MD5.Create()";
    public string Verbatim = @"HashAlgorithmName.SHA1";
    public string Interpolated(string x) => $"{x} uses SHA1.Create()";
}
