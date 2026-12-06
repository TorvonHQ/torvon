using System.Security.Cryptography;

public class Params
{
    public RSAParameters Make() => new RSAParameters
    {
        Exponent = new byte[] { 1, 0, 1 },
    };
}
