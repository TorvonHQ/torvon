using System.IO;
using System.Security.Cryptography.X509Certificates;

public class Loader
{
    public X509Certificate2 Load(string path) => new X509Certificate2(File.ReadAllBytes(path));
}
