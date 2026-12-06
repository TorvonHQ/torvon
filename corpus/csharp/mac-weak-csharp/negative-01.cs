using System.Security.Cryptography;

public class Notes
{
    // new HMACMD5(key) was replaced.
    public string Plain = "new HMACMD5(key)";
    public string Verbatim = @"HMACMD5.HashData(key, data)";
}
