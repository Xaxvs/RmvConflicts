package io.github.xaxvs.rmvconflicts.api.dto.response;

import io.github.xaxvs.rmvconflicts.fileclaim.ClaimState;
import io.github.xaxvs.rmvconflicts.fileclaim.FileType;

import java.time.Instant;

public record FileClaimResponse(

    Long id,
    String path,
    Instant createdAt,
    Instant expiresAt,
    Instant releasedAt,
    Long projectId,
    Long userId,
    FileType fileType,
    ClaimState claimState

) {}
