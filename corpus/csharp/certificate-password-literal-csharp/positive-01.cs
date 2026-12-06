using System.Security.Cryptography.X509Certificates;

public class Certificates
{
    public X509Certificate2 Load() => new X509Certificate2("server.pfx", "placeholder-not-a-secret");
}
