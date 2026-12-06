using System.Security.Cryptography;

public class Hash
{
    public byte[] Digest(byte[] data) => MD5.HashData(data);
}
