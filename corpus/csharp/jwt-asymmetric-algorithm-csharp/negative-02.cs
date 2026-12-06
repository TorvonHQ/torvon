using Microsoft.IdentityModel.Tokens;

public class Tokens
{
    // SecurityAlgorithms.RsaSha256 was replaced by a symmetric key for internal tokens.
    /* new SigningCredentials(key, "RS256") is gone */
    public SigningCredentials Make(SecurityKey key) =>
        new SigningCredentials(key, SecurityAlgorithms.HmacSha512);
}
