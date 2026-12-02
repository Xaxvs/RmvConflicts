package io.github.xaxvs.rmvconflicts.api.dto.response;

import io.github.xaxvs.rmvconflicts.user.UserStatus;

import java.time.Instant;

public record UserResponse(
    Long id,
    String displayName,
    String email,
    Instant createdAt,
    Instant lastActivityAt,
    UserStatus userStatus
) {
}
