using System.Net.Http;
using System.Security.Authentication;

public class Client
{
    public void Prepare(HttpClientHandler handler)
    {
        handler.SslProtocols = SslProtocols.Tls13;
    }
}
