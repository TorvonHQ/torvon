using System;
using System.Security.Cryptography;

public class Hash
{
    public HashAlgorithm Make(Func<HashAlgorithm> factory) => factory();

    public Type Kind() => typeof(MD5);

    public string Label() => nameof(SHA1);
}
