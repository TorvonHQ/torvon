using System;
using System.Net.Http;
using System.Net.Security;

public class Streams
{
    public Type Kind() => typeof(SslStream);

    public HttpClient Plain() => new HttpClient();
}
