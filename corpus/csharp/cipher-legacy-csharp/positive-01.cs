using System.Security.Cryptography;

public class Crypt
{
    public SymmetricAlgorithm Make() => TripleDES.Create();
}
