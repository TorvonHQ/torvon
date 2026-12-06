using System;
using System.Security.Cryptography.X509Certificates;

public class Certificates
{
    public Type Kind() => typeof(X509Certificate2);

    public string Subject(X509Certificate2 certificate) => certificate.Subject;
}
