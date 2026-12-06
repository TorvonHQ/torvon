using System.Security.Cryptography;

public class Keys
{
    public RSA Default() => RSA.Create();

    public RSA FromSize(int size) => RSA.Create(size);

    public RSACryptoServiceProvider FromParameters(CspParameters parameters) => new RSACryptoServiceProvider(parameters);
}
