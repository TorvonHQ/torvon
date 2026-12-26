using System.Security.Cryptography;

class Authenticated
{
    void Run(byte[] key)
    {
        var cipher = new AesGcm(key);
    }
}
