using Microsoft.IdentityModel.Tokens;

public class Notes
{
    // SecurityAlgorithms.HmacSha256 was replaced for external tokens.
    public string Plain = "SecurityAlgorithms.HmacSha256";
    public string Verbatim = @"new SigningCredentials(key, ""HS256"")";
}
