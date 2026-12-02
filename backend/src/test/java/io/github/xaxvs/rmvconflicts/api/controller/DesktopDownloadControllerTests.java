package io.github.xaxvs.rmvconflicts.api.controller;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.get;
import static org.springframework.test.web.servlet.result.MockMvcResultMatchers.content;
import static org.springframework.test.web.servlet.result.MockMvcResultMatchers.status;

import java.nio.file.Files;
import java.nio.file.Path;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import org.springframework.http.ContentDisposition;
import org.springframework.http.HttpHeaders;
import org.springframework.http.MediaType;
import org.springframework.test.web.servlet.MockMvc;
import org.springframework.test.web.servlet.setup.MockMvcBuilders;

class DesktopDownloadControllerTests {
  @TempDir Path releases;
  private MockMvc mvc;

  @BeforeEach
  void setUp() {
    mvc = MockMvcBuilders.standaloneSetup(new DesktopDownloadController(releases.toString())).build();
  }

  @Test
  void landingPageListsBothArchitectures() throws Exception {
    var page = mvc.perform(get("/desktop/download"))
        .andExpect(status().isOk())
        .andExpect(content().contentTypeCompatibleWith(MediaType.TEXT_HTML))
        .andReturn().getResponse().getContentAsString();
    assertTrue(page.contains("windows-x64.exe"));
    assertTrue(page.contains("windows-arm64.exe"));
  }

  @ParameterizedTest
  @ValueSource(strings = {"windows-x64.exe", "windows-arm64.exe"})
  void servesNamedWindowsReleaseAsAnAttachment(String filename) throws Exception {
    byte[] binary = {0x4d, 0x5a, 0, (byte) 0xff};
    Files.write(releases.resolve(filename), binary);
    var response = mvc.perform(get("/desktop/download/" + filename))
        .andExpect(status().isOk())
        .andExpect(content().bytes(binary))
        .andReturn().getResponse();
    var disposition = ContentDisposition.parse(response.getHeader(HttpHeaders.CONTENT_DISPOSITION));
    assertEquals("attachment", disposition.getType());
    assertEquals("RmvConflicts-" + filename, disposition.getFilename());
  }

  @Test
  void missingEmptyAndUnlistedFilesReturnNotFound() throws Exception {
    Files.createFile(releases.resolve("windows-arm64.exe"));
    Files.writeString(releases.resolve("notes.txt"), "private build notes");
    mvc.perform(get("/desktop/download/windows-x64.exe")).andExpect(status().isNotFound());
    mvc.perform(get("/desktop/download/windows-arm64.exe")).andExpect(status().isNotFound());
    mvc.perform(get("/desktop/download/notes.txt")).andExpect(status().isNotFound());
  }
}
