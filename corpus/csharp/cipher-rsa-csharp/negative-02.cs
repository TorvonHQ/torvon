using System.Security.Cryptography;

public class Crypt
{
    public byte[] Open(ICryptoTransform transform, byte[] data) => transform.TransformFinalBlock(data, 0, data.Length);

    public string Message(string text) => text.Encrypt();
}

public static class Extensions
{
    public static string Encrypt(this string text) => text;
}
