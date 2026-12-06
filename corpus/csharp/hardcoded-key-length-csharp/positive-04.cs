using System.Security.Cryptography;

public class Keys
{
    public RSACryptoServiceProvider Make() => new RSACryptoServiceProvider { KeySize = 2048 };

    public ECDsaCng Curve() => new ECDsaCng(384);
}
