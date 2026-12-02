package io.github.xaxvs.rmvconflicts.email;

import org.springframework.mail.SimpleMailMessage;
import org.springframework.mail.javamail.JavaMailSender;
import org.springframework.scheduling.annotation.Async;
import org.springframework.stereotype.Service;

@Service
public class EmailService {

  private final JavaMailSender mailSender;

  public EmailService(JavaMailSender mailSender) {
    this.mailSender = mailSender;
  }

  @Async
  public void sendSimpleEmail(String to, String subject, String body) {
    try {
      SimpleMailMessage message = new SimpleMailMessage();
      message.setFrom("noreply@mail.xaxvs.dev");
      message.setTo(to);
      message.setSubject(subject);
      message.setText(body);

      mailSender.send(message);
      System.out.println(">>> EMAIL SENT SUCCESSFULLY TO: " + to);
    } catch (Exception e) {
      System.err.println(">>> FAILED TO SEND EMAIL: " + e.getMessage());
      e.printStackTrace();
    }
  }
}
