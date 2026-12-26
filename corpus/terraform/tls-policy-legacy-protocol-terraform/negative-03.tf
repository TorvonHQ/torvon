resource "aws_lb_listener" "a" {
  ssl_policy = "ELBSecurityPolicy-FS-2018-06"
}
