using System.Security.Cryptography;

public class Keys
{
    public DSA Old() => new DSACryptoServiceProvider();

    public ECDiffieHellman Agree() => ECDiffieHellman.Create();
}
