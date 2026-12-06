using System;
using System.Collections.Generic;
using System.Net.Security;

public class Suites
{
    public CipherSuitesPolicy Make(IEnumerable<TlsCipherSuite> fromSettings) =>
        new CipherSuitesPolicy(fromSettings);

    public Type Kind() => typeof(CipherSuitesPolicy);
}
