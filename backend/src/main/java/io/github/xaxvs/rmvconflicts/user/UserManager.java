package io.github.xaxvs.rmvconflicts.user;

import io.github.xaxvs.rmvconflicts.api.pageable.PageableUtils;
import io.github.xaxvs.rmvconflicts.specifications.UserSpecifications;
import jakarta.transaction.Transactional;
import jakarta.validation.constraints.NotNull;
import java.time.Instant;
import java.util.Locale;
import java.util.Optional;
import org.springframework.data.domain.Page;
import org.springframework.http.HttpStatus;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Service;
import org.springframework.web.server.ResponseStatusException;

@Service
public class UserManager {

  private final UserRepository userRepository;
  private final PasswordEncoder passwordEncoder;

  public UserManager(UserRepository userRepository, PasswordEncoder passwordEncoder) {
    this.userRepository = userRepository;
    this.passwordEncoder = passwordEncoder;
  }

  @Transactional
  public User createUser(String displayName, String email, String password) {
    String username = displayName.trim().toLowerCase(Locale.ROOT);
    String normalizedEmail = email.trim().toLowerCase(Locale.ROOT);
    // Serialize registrations for the same identity across API processes. Older
    // databases enforce uniqueness on username alone. Always lock username first.
    userRepository.lockRegistrationKey(1, username);
    userRepository.lockRegistrationKey(2, normalizedEmail);
    if (userRepository.existsByUsername(username) || userRepository.existsByEmail(normalizedEmail)) {
      throw new ResponseStatusException(HttpStatus.CONFLICT, "Username or email is already in use");
    }
    return userRepository.save(new User(username, normalizedEmail, passwordEncoder.encode(password)));
  }

  @Transactional
  public User login(String email, String password) {
    User user =
        userRepository
            .findOne(UserSpecifications.emailMatches(email))
            .orElseThrow(
                () -> new ResponseStatusException(HttpStatus.UNAUTHORIZED, "Invalid credentials"));

    if (!passwordEncoder.matches(password, user.getPasswordHash())) {
      throw new ResponseStatusException(HttpStatus.UNAUTHORIZED, "Invalid credentials");
    }
    user.setLastActivityAt(Instant.now());
    return user;
  }

  @Transactional
  public void deleteUser(@NotNull Long id) {
    User user = getUser(id);
    userRepository.delete(user);
  }

  public User getUser(@NotNull Long id) {
    return getUserById(id)
        .orElseThrow(() -> new ResponseStatusException(HttpStatus.NOT_FOUND, "User not found"));
  }

  public User getUserByUsername(String username) {
    return userRepository
        .findOne(UserSpecifications.usernameMatches(username))
        .orElseThrow(() -> new ResponseStatusException(HttpStatus.NOT_FOUND, "User not found"));
  }

  public Optional<User> getUserById(@NotNull Long id) {
    return userRepository.findById(id);
  }

  public Page<User> findUsers(
      int page, int size, String direction, String sortBy, UserStatus userStatus, String query) {
    return userRepository.findAll(
        UserSpecifications.statusMatches(userStatus)
            .and(UserSpecifications.usernameOrEmailMatches(query)),
        PageableUtils.createPageable(page, size, direction, sortBy));
  }
}
