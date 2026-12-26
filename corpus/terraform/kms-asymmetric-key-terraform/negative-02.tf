variable "spec" {}

resource "aws_kms_key" "unknown" {
  customer_master_key_spec = var.spec
}
