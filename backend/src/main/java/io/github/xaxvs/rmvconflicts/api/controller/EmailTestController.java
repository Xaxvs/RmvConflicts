package io.github.xaxvs.rmvconflicts.api.controller;

import io.github.xaxvs.rmvconflicts.email.EmailService;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class EmailTestController {

  private final EmailService emailService;

  public EmailTestController(EmailService emailService) {
    this.emailService = emailService;
  }

  // example usage: POST /
  public String sendTestEmail(@RequestParam String to) {
    emailService.sendSimpleEmail(
        to,
        "Test Email from rmv_conflicts",
        "If you are reading this, Resend + Spring Boot SMTP works!");
    return "Email queued for " + to;
  }
}
