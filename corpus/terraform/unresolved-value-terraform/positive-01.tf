resource "aws_kms_key" "variable" {
  customer_master_key_spec = var.spec
}

resource "aws_kms_key" "conditional" {
  customer_master_key_spec = var.pq ? "ML_DSA_65" : "RSA_2048"
}

resource "aws_kms_key" "call" {
  customer_master_key_spec = upper("rsa_2048")
}

resource "aws_kms_key" "interpolated" {
  customer_master_key_spec = "RSA_${var.bits}"
}
