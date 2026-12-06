using System.Net.Security;
using System.Security.Authentication;

public class Client
{
    public void Connect(SslStream stream)
    {
        stream.AuthenticateAsClient("host", null, SslProtocols.Tls12, false);
    }
}
