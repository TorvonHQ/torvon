using System.Security.Cryptography;

public class Hash
{
    public byte[] Weak(byte[] data) => SHA1.HashData(data);

    public HashAlgorithm Other(string name) => HashAlgorithm.Create(name);
}
