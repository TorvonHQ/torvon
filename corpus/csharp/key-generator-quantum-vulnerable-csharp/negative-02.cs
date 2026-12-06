using System;
using System.Security.Cryptography;

public class Keys
{
    public Type Kind() => typeof(RSA);

    public Aes Symmetric() => Aes.Create();

    public string Label() => nameof(ECDsa);
}
