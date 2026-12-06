using System.Security.Cryptography.X509Certificates;

public class Certificates
{
    public X509Certificate2 Load(byte[] data) => new X509Certificate2(data);
}
