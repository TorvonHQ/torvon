using Microsoft.IdentityModel.Tokens;

public class Tokens
{
    public SigningCredentials Make(SecurityKey key) =>
        new SigningCredentials(key, SecurityAlgorithms.HmacSha256);

    public string Digest => SecurityAlgorithms.Sha256;
}
