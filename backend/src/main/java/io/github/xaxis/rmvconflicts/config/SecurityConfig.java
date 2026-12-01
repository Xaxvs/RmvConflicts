package io.github.xaxis.rmvconflicts.config;

import jakarta.servlet.http.HttpServletResponse;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;
import org.springframework.http.HttpMethod;
import org.springframework.security.config.Customizer;
import org.springframework.security.config.annotation.web.builders.HttpSecurity;
import org.springframework.security.config.annotation.web.configuration.EnableWebSecurity;
import org.springframework.security.config.annotation.web.configurers.AbstractHttpConfigurer;
import org.springframework.security.config.http.SessionCreationPolicy;
import org.springframework.security.crypto.bcrypt.BCryptPasswordEncoder;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.security.web.SecurityFilterChain;
import org.springframework.security.web.authentication.UsernamePasswordAuthenticationFilter;

@Configuration
@EnableWebSecurity
public class SecurityConfig {

  @Bean
  public SecurityFilterChain securityFilterChain(HttpSecurity http, JwtAuthFilter jwtAuthFilter) {
    String[] downloadPaths = {
      "/desktop/download", "/desktop/download/windows-x64.exe", "/desktop/download/windows-arm64.exe"
    };
    http.csrf(AbstractHttpConfigurer::disable)
        .cors(Customizer.withDefaults())
        .sessionManagement(
            session -> session.sessionCreationPolicy(SessionCreationPolicy.STATELESS))
        .exceptionHandling(ex ->
            ex.authenticationEntryPoint(
                (req, res, e) -> res.sendError(HttpServletResponse.SC_UNAUTHORIZED)))
        .authorizeHttpRequests(auth ->
            auth.requestMatchers(HttpMethod.POST, "/users", "/users/login", "/auth",
                                     "/desktop/register", "/desktop/login")
                .permitAll()
                .requestMatchers(HttpMethod.GET, downloadPaths).permitAll()
                .requestMatchers(HttpMethod.HEAD, downloadPaths).permitAll()
                .requestMatchers(HttpMethod.GET, "/desktop/me").authenticated()
                .requestMatchers("/desktop", "/desktop/**").denyAll()
                .requestMatchers("/error")
                .permitAll()
                .anyRequest()
                .authenticated())
        .addFilterBefore(jwtAuthFilter, UsernamePasswordAuthenticationFilter.class);

    return http.build();
  }

  @Bean
  public PasswordEncoder passwordEncoder() {
    return new BCryptPasswordEncoder();
  }
}
