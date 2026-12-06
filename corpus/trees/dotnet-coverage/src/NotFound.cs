using System.Security.Cryptography;
using Crypto = System.Security.Cryptography.RSA;

namespace Shop;

public class NotFound
{
    // A using alias hides the type name: not found, and listed in the not-measured notes.
    public object Aliased() => Crypto.Create(2048);

    // A re-assigned name does not resolve to a constant, so no key length is reported.
    public RSA Reassigned()
    {
        var bits = 1024;
        bits = Compute();
        return RSA.Create(bits);
    }

    private static int Compute() => 2048;
}
