using System.Security.Cryptography;

public class Mac
{
    public byte[] Tag(byte[] key, byte[] data) => HMACSHA1.HashData(key, data);
}
