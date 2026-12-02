package io.github.xaxvs.rmvconflicts.api.dto.request;

import io.github.xaxvs.rmvconflicts.membership.ProjectRole;
import jakarta.validation.constraints.NotNull;

public record UserMembershipCreationRequest(
    @NotNull Long projectId,
    @NotNull Long userId,
    @NotNull ProjectRole projectRole
) {
}
