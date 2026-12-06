using System.Security.Cryptography.X509Certificates;

public class Notes
{
    // new X509Certificate2(data) is used by the loader class.
    public string Plain = "new X509Store(StoreName.My)";
    public string Verbatim = @"builder.ProtectKeysWithCertificate(thumbprint)";
}
