resource "aws_acmpca_certificate_authority" "pq" {
  certificate_authority_configuration {
    key_algorithm = "ML_DSA_87"
    signing_algorithm = "SHA512WITHRSA"
  }
}
