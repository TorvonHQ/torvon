using System.Security.Cryptography;

public class Params
{
    public void Fix(ref RSAParameters parameters)
    {
        parameters.Exponent = new byte[] { 1, 0, 1 };
    }
}
