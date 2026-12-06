using System.Security.Cryptography;

public class Params
{
    public RSAParameters Make(byte[] exponent) => new RSAParameters { Exponent = exponent };

    public byte[] Read(RSA rsa) => rsa.ExportParameters(false).Exponent;
}
