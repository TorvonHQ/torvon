resource "aws_kms_key" "rsa" {
  customer_master_key_spec = "RSA_2048"
}

resource "aws_kms_key" "default" {
}
