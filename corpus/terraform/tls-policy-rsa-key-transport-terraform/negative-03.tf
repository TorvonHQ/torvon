resource "aws_lb_listener" "a" {
  ssl_policy = "ELBSecurityPolicy-2016-08"
}
