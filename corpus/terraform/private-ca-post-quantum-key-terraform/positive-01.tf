resource "aws_acmpca_certificate_authority" "low" {
  certificate_authority_configuration {
    key_algorithm = "ML_DSA_44"
    signing_algorithm = "SHA512WITHRSA"
  }
}

resource "aws_acmpca_certificate_authority" "high" {
  certificate_authority_configuration {
    key_algorithm = "ML_DSA_87"
    signing_algorithm = "SHA512WITHRSA"
  }
}
