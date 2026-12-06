using System.Security.Cryptography;

public class Notes
{
    public string Plain = "RSAParameters { Exponent = new byte[] { 1, 0, 1 } }";
    public string Verbatim = @"parameters.Exponent = new byte[] { 1, 0, 1 }";
    public string Interpolated(string x) => $"{x} fixes the Exponent";
}
