using Microsoft.AspNetCore.DataProtection;

public class Startup
{
    public void Configure(IDataProtectionBuilder builder, dynamic fromSettings)
    {
        builder.UseCryptographicAlgorithms(fromSettings);
    }
}
