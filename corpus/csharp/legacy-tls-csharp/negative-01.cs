using System.Net;
using System.Security.Authentication;

public class Options
{
    public SslProtocols Modern => SslProtocols.Tls12 | SslProtocols.Tls13;

    public SslProtocols None => SslProtocols.None;

    public SecurityProtocolType System => SecurityProtocolType.SystemDefault;
}
