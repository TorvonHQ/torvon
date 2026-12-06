using System.Security.Cryptography;

public class Params
{
    // Exponent = new byte[] { 1, 0, 1 } was replaced by a value read from the key.
    /* RSAParameters are exported, not written, here */
    public RSAParameters Export(RSA rsa) => rsa.ExportParameters(false);
}
