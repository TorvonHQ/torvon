using System.Security.Cryptography;

namespace Payments;

public class Signer
{
    public void Prepare()
    {
        using var rsa = RSA.Create();
        rsa.KeySize = 2048;
    }
}
