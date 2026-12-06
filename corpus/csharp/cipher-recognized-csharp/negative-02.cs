using System.Security.Cryptography;

public class Crypt
{
    public SymmetricAlgorithm Legacy() => DES.Create();
}
