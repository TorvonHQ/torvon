using System.Security.Cryptography;

public class Crypt
{
    public SymmetricAlgorithm Make() => Aes.Create();
}
