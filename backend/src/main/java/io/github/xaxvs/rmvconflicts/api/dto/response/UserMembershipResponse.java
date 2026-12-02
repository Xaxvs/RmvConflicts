package io.github.xaxvs.rmvconflicts.api.dto.response;

import io.github.xaxvs.rmvconflicts.membership.ProjectRole;

public record UserMembershipResponse(
    Long id,
    Long projectId,
    Long userId,
    ProjectRole projectRole
) {
}
