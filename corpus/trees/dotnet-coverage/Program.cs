using System.Security.Cryptography;

var builder = WebApplication.CreateBuilder(args);
using var rsa = RSA.Create();
var digest = SHA256.HashData(new byte[] { 1, 2, 3 });
var app = builder.Build();
app.Run();
