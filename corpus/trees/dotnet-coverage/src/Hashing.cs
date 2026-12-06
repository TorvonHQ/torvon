using System.Security.Cryptography;

namespace Shop;

public class Hashing
{
    public byte[] Modern(byte[] data) => SHA512.HashData(data);

    public byte[] Weak(byte[] data) => MD5.HashData(data);

    public HashAlgorithm Chosen() => HashAlgorithm.Create("SHA384");
}
