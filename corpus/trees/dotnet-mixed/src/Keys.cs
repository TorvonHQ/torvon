using System.Security.Cryptography;

namespace Payments.Crypto;

public class Keys
{
    public RSA Signing() => RSA.Create(2048);

    public RSACryptoServiceProvider Legacy() => new RSACryptoServiceProvider(1024);
}
