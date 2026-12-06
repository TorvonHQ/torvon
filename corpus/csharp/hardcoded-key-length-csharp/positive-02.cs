using System.Security.Cryptography;

public class Keys
{
    private const int Bits = 3072;

    public DSA MakeDsa() => DSA.Create(Bits);

    public RSACryptoServiceProvider MakeProvider() => new RSACryptoServiceProvider(2048);
}
