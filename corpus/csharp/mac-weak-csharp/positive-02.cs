using System.Security.Cryptography;

public class Mac
{
    public byte[] Tag(byte[] key, byte[] data) => HMACMD5.HashData(key, data);
}
