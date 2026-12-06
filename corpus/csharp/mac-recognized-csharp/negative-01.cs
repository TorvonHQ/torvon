using System.Security.Cryptography;

public class Notes
{
    // new HMACSHA256(key) is what the old code used.
    public string Plain = "new HMACSHA256(key)";
    public string Verbatim = @"HMACSHA512.HashData(key, data)";
}
