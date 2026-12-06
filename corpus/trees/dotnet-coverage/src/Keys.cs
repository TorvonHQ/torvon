using System.Security.Cryptography;

namespace Shop;

public class Keys
{
    public RSA Rsa() => RSA.Create(3072);

    public DSA Dsa() => new DSACryptoServiceProvider(1024);

    public ECDsa Ecdsa() => ECDsa.Create(ECCurve.NamedCurves.nistP256);

    public ECDiffieHellman Ecdh() => ECDiffieHellman.Create(ECCurve.CreateFromFriendlyName("nistP384"));

    public RSAParameters Fixed() => new RSAParameters { Exponent = new byte[] { 1, 0, 1 } };
}
