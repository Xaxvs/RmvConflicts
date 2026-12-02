package io.github.xaxvs.rmvconflicts.api.exceptions;

public record ApiError(
    String code,
    String message
) {
}
