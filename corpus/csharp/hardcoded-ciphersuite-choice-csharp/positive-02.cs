using System.Collections.Generic;
using System.Net.Security;

public class Suites
{
    public CipherSuitesPolicy Make() => new CipherSuitesPolicy(
        new List<TlsCipherSuite> { TlsCipherSuite.TLS_AES_256_GCM_SHA384 });
}
