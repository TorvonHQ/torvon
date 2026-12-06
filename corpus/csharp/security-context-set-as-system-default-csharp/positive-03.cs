using System.Net;

public class Startup
{
    public void Configure(SecurityProtocolType fromSettings)
    {
        ServicePointManager.SecurityProtocol = fromSettings;
    }
}
