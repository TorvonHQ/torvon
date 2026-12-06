using System.Security.Cryptography;

public class Mac
{
    public byte[] Tag(byte[] key, byte[] data) => HMACSHA512.HashData(key, data);
}
