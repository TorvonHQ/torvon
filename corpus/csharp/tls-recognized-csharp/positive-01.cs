using System.IO;
using System.Net.Security;

public class Streams
{
    public SslStream Wrap(Stream inner) => new SslStream(inner);
}
