using System.Security.Cryptography;

public class Notes
{
    public string Plain = "RSA.Create(1024)";
    public string Verbatim = @"new RSACryptoServiceProvider(1024)";
    public string Interpolated(int n) => $"RSA.Create({n}) and KeySize = 2048";
}
