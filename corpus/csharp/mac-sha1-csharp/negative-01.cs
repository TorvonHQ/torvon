using System.Security.Cryptography;

public class Notes
{
    // new HMACSHA1(key) was replaced.
    public string Plain = "new HMACSHA1(key)";
    public string Verbatim = @"HMACSHA1.HashData(key, data)";
}
