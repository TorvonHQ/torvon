using System.Security.Cryptography;

public class Mac
{
    public HMAC Make(byte[] key) => new HMACSHA1(key);
}
