using System.Security.Cryptography;

namespace Shop;

public class Ciphers
{
    public Aes Current() => Aes.Create();

    public SymmetricAlgorithm Legacy() => TripleDES.Create();
}
