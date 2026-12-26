variable "algorithm" {}

resource "tls_private_key" "unknown" {
  algorithm = var.algorithm
}
