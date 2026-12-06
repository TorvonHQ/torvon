using System;
using System.Security.Authentication;

public class Options
{
    public SslProtocols Chosen(SslProtocols fromSettings) => fromSettings;

    public Type Kind() => typeof(SslProtocols);
}
