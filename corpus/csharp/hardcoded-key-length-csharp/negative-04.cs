using System;
using System.Security.Cryptography;

public class Keys
{
    private int bits;

    public void Configure(int n) { bits = n; }

    public RSA Make() => RSA.Create(bits);

    public Type Kind() => typeof(RSA);

    public string Label() => nameof(RSA.Create);
}
