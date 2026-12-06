using System.Security.Cryptography;

namespace Payments.Crypto.Tests;

public class KeysTests
{
    public RSA Weak() => RSA.Create(1024);
}
