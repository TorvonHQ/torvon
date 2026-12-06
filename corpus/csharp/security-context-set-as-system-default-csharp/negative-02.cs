using System.Net;

public class Startup
{
    // ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12 was removed.
    /* the process-wide protocol is no longer set here (ServicePointManager) */
    public int Limit => ServicePointManager.DefaultConnectionLimit;
}
