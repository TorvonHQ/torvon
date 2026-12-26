resource "aws_kms_key" "post_quantum" {
  customer_master_key_spec = "ML_DSA_65"
  key_usage                = "SIGN_VERIFY"
}

resource "aws_acm_certificate" "web" {
  domain_name = "example.com"
}

resource "aws_acmpca_certificate_authority" "root" {
  certificate_authority_configuration {
    key_algorithm     = "RSA_4096"
    signing_algorithm = "SHA512WITHRSA"
  }
}

resource "aws_acmpca_certificate_authority" "next" {
  certificate_authority_configuration {
    key_algorithm     = "ML_DSA_87"
    signing_algorithm = "ML_DSA_87"
  }
}

resource "tls_private_key" "host" {
  algorithm = "ECDSA"
}
