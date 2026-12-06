using System.Net.Security;
using System.Security.Authentication;
using System.Security.Cryptography.X509Certificates;

public class Client
{
    public void Connect(SslStream stream, X509CertificateCollection certificates, SslProtocols fromSettings)
    {
        stream.AuthenticateAsClient("host");
        stream.AuthenticateAsClient("host", certificates, fromSettings, true);
    }
}
