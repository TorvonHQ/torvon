using System.Security.Cryptography;

public class Keys
{
    public RSA Make() => RSA.Create();

    public ECDsa Curve() => ECDsa.Create();
}
