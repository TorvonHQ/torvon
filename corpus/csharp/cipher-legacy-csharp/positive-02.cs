using System.Security.Cryptography;

public class Crypt
{
    public SymmetricAlgorithm Old() => new DESCryptoServiceProvider();

    public SymmetricAlgorithm Older() => new RC2CryptoServiceProvider();
}
