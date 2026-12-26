using System.Security.Cryptography;

class Joined
{
    void Keys(RSA given)
    {
        var small = RSA.Create(1024);
        given.KeySize = 1024;
    }
}
