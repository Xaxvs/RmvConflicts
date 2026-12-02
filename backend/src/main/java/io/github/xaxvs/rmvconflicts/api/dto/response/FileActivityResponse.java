package io.github.xaxvs.rmvconflicts.api.dto.response;

public record FileActivityResponse(
    Long id, String filePath, String activityType, String timestamp
) {}
