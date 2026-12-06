using System.Security.Cryptography;

public class Hash
{
    public HashAlgorithm Make() => new SHA512Managed();

    public HashAlgorithmName Name() => HashAlgorithmName.SHA384;
}
