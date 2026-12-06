using System.IO;
using System.Security.Cryptography;

public class Loader
{
    public RSA Load(string path)
    {
        var rsa = RSA.Create();
        rsa.ImportFromPem(File.ReadAllText(path));
        return rsa;
    }
}
