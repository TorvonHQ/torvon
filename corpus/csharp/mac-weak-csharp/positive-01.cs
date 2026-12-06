using System.Security.Cryptography;

public class Mac
{
    public HMAC Make(byte[] key) => new HMACMD5(key);
}
