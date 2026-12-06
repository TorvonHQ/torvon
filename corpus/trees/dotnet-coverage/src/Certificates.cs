using System.Security.Cryptography.X509Certificates;

namespace Shop;

public class Certificates
{
    public X509Certificate2 Load(byte[] data) => new X509Certificate2(data);

    public X509Certificate2 Protected() => new X509Certificate2("server.pfx", "placeholder-not-a-secret");
}
