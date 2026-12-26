resource "aws_acm_certificate" "algorithm" {
  key_algorithm = local.missing
}
