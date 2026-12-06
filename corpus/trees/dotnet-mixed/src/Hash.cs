using System.Security.Cryptography;

namespace Payments.Crypto;

public class Hash
{
    public byte[] Checksum(byte[] data)
    {
        using var sha = SHA1.Create();
        return sha.ComputeHash(data);
    }

    public byte[] Old(byte[] data) => MD5.HashData(data);

    public byte[] Modern(byte[] data) => SHA256.HashData(data);
}
