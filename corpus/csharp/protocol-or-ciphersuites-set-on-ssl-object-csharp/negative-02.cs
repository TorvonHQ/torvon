using System.Net.Security;

public class Client
{
    // stream.AuthenticateAsClient("host", null, SslProtocols.Tls12, false) was removed.
    /* AuthenticateAsServer(certificate, false, SslProtocols.Tls12, true) is gone */
    public void Connect(SslStream stream) => stream.AuthenticateAsClient("host");
}
