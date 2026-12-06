using System.Security.Cryptography;

public class Keys
{
    public RSA Make() => RSA.Create(1024);
}
