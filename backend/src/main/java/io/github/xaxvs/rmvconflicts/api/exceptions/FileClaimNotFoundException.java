package io.github.xaxvs.rmvconflicts.api.exceptions;

public class FileClaimNotFoundException extends RuntimeException {
  public FileClaimNotFoundException(long id) {
    super("No file claim found with id: " + id);
  }
}
