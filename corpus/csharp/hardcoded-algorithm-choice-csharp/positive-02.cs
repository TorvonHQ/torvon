using System.Security.Cryptography;

public class Choice
{
    public object Make() => CryptoConfig.CreateFromName("RSA");

    public SymmetricAlgorithm Symmetric() => SymmetricAlgorithm.Create(@"AES");
}
