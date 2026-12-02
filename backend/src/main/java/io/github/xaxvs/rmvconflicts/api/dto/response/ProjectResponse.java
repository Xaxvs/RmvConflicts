package io.github.xaxvs.rmvconflicts.api.dto.response;

import io.github.xaxvs.rmvconflicts.action.Action;
import io.github.xaxvs.rmvconflicts.membership.UserMembership;

import java.time.Instant;
import java.util.List;
import java.util.Set;

public record ProjectResponse(
    Long id,
    List<Action> actions,
    Set<UserMembership> members,
    String name,
    Instant lastActivityAt,
    Instant createdAt,
    Long ownerId,
    String ownerUsername,
    String githubRepositoryUrl
) {
}
