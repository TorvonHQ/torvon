using System.Security.Authentication;

public class Client
{
    // handler.SslProtocols = SslProtocols.Tls12 was removed: the system chooses.
    /* ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12 is gone */
    public SslProtocols Read(SslProtocols current) => current;
}
