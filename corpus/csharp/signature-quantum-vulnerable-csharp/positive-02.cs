using System.Security.Cryptography;

public class Verifier
{
    public bool Check(ECDsa key, byte[] data, byte[] signature) =>
        key.VerifyData(data, signature, HashAlgorithmName.SHA384);
}
