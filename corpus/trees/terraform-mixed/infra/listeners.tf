resource "aws_lb_listener" "defaulted" {
  protocol = "HTTPS"
}

resource "aws_alb_listener" "hybrid" {
  protocol   = "TLS"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-2-Res-PQ-2025-09"
}

resource "aws_lb_listener" "pure" {
  protocol   = "HTTPS"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-3-CNSA2-INTEROP1-FIPS-PQ-2026-07"
}

resource "aws_lb_listener" "from_variable" {
  protocol   = "HTTPS"
  ssl_policy = var.ssl_policy
}
