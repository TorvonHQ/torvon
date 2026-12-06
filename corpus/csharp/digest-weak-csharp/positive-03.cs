using System.Security.Cryptography;

public class Hash
{
    public HashAlgorithm Old() => new MD5CryptoServiceProvider();

    public HashAlgorithm Older() => new SHA1Managed();
}
