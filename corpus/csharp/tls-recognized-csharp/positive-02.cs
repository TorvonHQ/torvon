using Microsoft.AspNetCore.Hosting;
using Microsoft.AspNetCore.Server.Kestrel.Core;

public class Hosting
{
    public void Configure(ListenOptions listen) { listen.UseHttps(); }
}
