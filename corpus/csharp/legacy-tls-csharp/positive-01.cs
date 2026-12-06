using System.Net.Http;
using System.Security.Authentication;

public class Client
{
    public HttpClientHandler Make() => new HttpClientHandler { SslProtocols = SslProtocols.Tls11 };
}
