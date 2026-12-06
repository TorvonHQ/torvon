using System.Net.Security;
using System.Security.Authentication;
using System.Security.Cryptography.X509Certificates;
using System.Threading.Tasks;

public class Server
{
    public async Task Accept(SslStream stream, X509Certificate certificate)
    {
        await stream.AuthenticateAsServerAsync(certificate, false, SslProtocols.Tls12, true);
    }
}
