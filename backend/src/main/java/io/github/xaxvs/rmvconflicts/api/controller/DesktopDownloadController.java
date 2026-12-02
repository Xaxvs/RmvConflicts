package io.github.xaxvs.rmvconflicts.api.controller;

import java.io.IOException;
import java.nio.file.Path;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.core.io.ClassPathResource;
import org.springframework.core.io.FileSystemResource;
import org.springframework.core.io.Resource;
import org.springframework.http.ContentDisposition;
import org.springframework.http.HttpHeaders;
import org.springframework.http.MediaType;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
public class DesktopDownloadController {
  private final Path downloadDirectory;

  public DesktopDownloadController(@Value("${rmvconflicts.download-dir:}") String downloadDirectory) {
    this.downloadDirectory = downloadDirectory.isBlank() ? null : Path.of(downloadDirectory);
  }

  @GetMapping(value = "/desktop/download", produces = MediaType.TEXT_HTML_VALUE)
  public Resource downloadPage() {
    return new ClassPathResource("desktop-downloads.html");
  }

  @GetMapping("/desktop/download/windows-x64.exe")
  public ResponseEntity<Resource> downloadX64() throws IOException {
    return download("windows-x64.exe");
  }

  @GetMapping("/desktop/download/windows-arm64.exe")
  public ResponseEntity<Resource> downloadArm64() throws IOException {
    return download("windows-arm64.exe");
  }

  private ResponseEntity<Resource> download(String filename) throws IOException {
    Resource file = downloadDirectory == null
        ? new ClassPathResource("desktop-downloads/" + filename)
        : new FileSystemResource(downloadDirectory.resolve(filename));
    if (!file.isReadable()) {
      return ResponseEntity.notFound().build();
    }
    long length = file.contentLength();
    if (length <= 0) {
      return ResponseEntity.notFound().build();
    }
    var attachment = ContentDisposition.attachment().filename("RmvConflicts-" + filename).build();
    return ResponseEntity.ok()
        .contentType(MediaType.APPLICATION_OCTET_STREAM)
        .contentLength(length)
        .header(HttpHeaders.CONTENT_DISPOSITION, attachment.toString())
        .body(file);
  }
}
