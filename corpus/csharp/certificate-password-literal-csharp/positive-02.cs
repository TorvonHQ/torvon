using System.Security.Cryptography.X509Certificates;

public class Certificates
{
    public X509Certificate2 Load(byte[] bytes) => new X509Certificate2(bytes, @"placeholder-not-a-secret", X509KeyStorageFlags.MachineKeySet);
}
