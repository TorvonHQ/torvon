using System.Security.Cryptography.X509Certificates;

public class Certificates
{
    public X509Store Open() => new X509Store(StoreName.My, StoreLocation.CurrentUser);
}
