using System.Security.Cryptography;

public class Mac
{
    public HMAC Weak(byte[] key) => new HMACSHA1(key);
}
