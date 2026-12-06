using System.Security.Cryptography;

public class Keys
{
    public RSA Make()
    {
        return RSA.Create(1024);
    }
}
