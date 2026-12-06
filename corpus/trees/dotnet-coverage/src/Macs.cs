using System.Security.Cryptography;

namespace Shop;

public class Macs
{
    public HMAC Current(byte[] key) => new HMACSHA256(key);

    public HMAC Old(byte[] key) => new HMACSHA1(key);

    public HMAC Broken(byte[] key) => new HMACMD5(key);
}
