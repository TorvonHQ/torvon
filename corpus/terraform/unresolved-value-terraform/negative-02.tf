resource "aws_kms_key" "default" {
}

resource "tls_private_key" "rsa" {
  algorithm = "RSA"
}
