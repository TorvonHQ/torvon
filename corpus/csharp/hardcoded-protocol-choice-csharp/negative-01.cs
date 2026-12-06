using System.Net;
using System.Net.Http;
using System.Security.Authentication;

public class Client
{
    public void Prepare(HttpClientHandler handler, SslProtocols fromSettings)
    {
        handler.SslProtocols = fromSettings;
        handler.SslProtocols = SslProtocols.None;
        ServicePointManager.SecurityProtocol = SecurityProtocolType.SystemDefault;
    }
}
