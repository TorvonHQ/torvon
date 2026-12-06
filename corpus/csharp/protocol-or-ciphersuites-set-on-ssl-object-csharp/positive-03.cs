using System.Net.Security;
using System.Security.Authentication;
using System.Security.Cryptography.X509Certificates;

public class Client
{
    public void Connect(SslStream stream, X509CertificateCollection certificates)
    {
        stream.AuthenticateAsClient("host", certificates, SslProtocols.Tls13, true);
    }
}
