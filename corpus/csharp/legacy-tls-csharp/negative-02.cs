using System.Security.Authentication;

public class Options
{
    // SslProtocols.Tls11 was removed from this client.
    /* SecurityProtocolType.Ssl3 is gone too */
    public SslProtocols Modern => SslProtocols.Tls13;
}
