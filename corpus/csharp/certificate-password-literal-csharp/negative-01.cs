using System.Security.Cryptography.X509Certificates;

public class Certificates
{
    public X509Certificate2 Load(string path, string fromSecretStore) => new X509Certificate2(path, fromSecretStore);

    public X509Certificate2 NoPassword(string path) => new X509Certificate2(path);

    public X509Certificate2 Empty(string path) => new X509Certificate2(path, "");
}
