resource "aws_alb_listener" "a" {
  protocol   = "TLS"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-2-2021-06"
}
