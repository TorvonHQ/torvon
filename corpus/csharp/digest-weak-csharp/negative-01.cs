using System.Security.Cryptography;

public class Hash
{
    public byte[] Digest(byte[] data) => SHA256.HashData(data);

    public HashAlgorithmName Name() => HashAlgorithmName.SHA256;

    public HashAlgorithm Make() => new SHA512Managed();
}
