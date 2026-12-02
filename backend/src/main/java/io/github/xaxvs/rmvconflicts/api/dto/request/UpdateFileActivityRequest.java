package io.github.xaxvs.rmvconflicts.api.dto.request;

import io.github.xaxvs.rmvconflicts.activity.ActivityType;

public record UpdateFileActivityRequest(
    Long projectId, Long userId, String filePath, ActivityType activityType) {}
