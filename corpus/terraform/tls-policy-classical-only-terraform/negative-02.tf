resource "aws_lb_listener" "http" {
  protocol   = "HTTP"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-2-2021-06"
}

resource "aws_lb_listener" "tcp" {
  protocol   = "TCP"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-2-2021-06"
}

resource "aws_lb_listener" "udp" {
  protocol   = "UDP"
  ssl_policy = "ELBSecurityPolicy-TLS13-1-2-2021-06"
}
