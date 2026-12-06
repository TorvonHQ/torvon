using System.Security.Authentication;
using Microsoft.AspNetCore.Hosting;

public static class Program
{
    public static void Configure(IWebHostBuilder builder)
    {
        builder.ConfigureKestrel(options =>
            options.ConfigureHttpsDefaults(https => https.SslProtocols = SslProtocols.Tls11));
    }
}
