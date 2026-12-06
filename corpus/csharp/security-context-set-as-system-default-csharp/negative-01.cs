using System.Net;

public class Startup
{
    public SecurityProtocolType Current() => ServicePointManager.SecurityProtocol;

    public void Limit() { ServicePointManager.DefaultConnectionLimit = 10; }
}
