package io.github.xaxvs.rmvconflicts.api.dto.request;

import io.github.xaxvs.rmvconflicts.activity.ActivityType;

public record CreateFileActivityRequest(
    Long id, String filePath, ActivityType activityType) {}
