using System.Security.Cryptography;

public class Hash
{
    public byte[] Digest(byte[] data) => SHA256.HashData(data);
}
