using Microsoft.IdentityModel.Tokens;

public class Notes
{
    public string Plain = "SecurityAlgorithms.RsaSha256";
    public string Verbatim = @"new SigningCredentials(key, ""ES256"")";
    public string Interpolated(string x) => $"{x} signs with SecurityAlgorithms.EcdsaSha256";
}
