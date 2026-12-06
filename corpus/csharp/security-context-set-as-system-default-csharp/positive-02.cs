using System.Net;

public class Startup
{
    public void Configure()
    {
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
    }
}
