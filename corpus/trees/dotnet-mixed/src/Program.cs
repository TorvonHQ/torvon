using System.Security.Cryptography;

var data = new byte[] { 1, 2, 3 };
using var rsa = RSA.Create();
var signature = rsa.SignData(data, HashAlgorithmName.SHA1, RSASignaturePadding.Pkcs1);
Console.WriteLine(signature.Length);
