using System.Security.Cryptography;

public class Hash
{
    public byte[] Digest(byte[] data)
    {
        using var sha = SHA1.Create();
        return sha.ComputeHash(data);
    }
}
