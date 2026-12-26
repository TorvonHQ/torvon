resource "aws_lb_listener" "http" {
  protocol   = "HTTP"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-3-CNSA2-INTEROP1-FIPS-PQ-2026-07"
}

resource "aws_lb_listener" "tcp" {
  protocol   = "TCP"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-3-CNSA2-INTEROP1-FIPS-PQ-2026-07"
}

resource "aws_lb_listener" "udp" {
  protocol   = "UDP"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-3-CNSA2-INTEROP1-FIPS-PQ-2026-07"
}
