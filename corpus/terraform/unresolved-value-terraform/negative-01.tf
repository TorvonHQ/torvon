locals {
  spec = "RSA_2048"
}

resource "aws_kms_key" "local" {
  customer_master_key_spec = local.spec
}
