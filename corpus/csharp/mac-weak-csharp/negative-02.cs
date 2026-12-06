using System.Security.Cryptography;

public class Mac
{
    public HMAC Make(byte[] key) => new HMACSHA256(key);
}
