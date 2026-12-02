package io.github.xaxvs.rmvconflicts.fileclaim;

import io.github.xaxvs.rmvconflicts.project.Project;
import io.github.xaxvs.rmvconflicts.user.User;
import jakarta.persistence.*;
import jakarta.validation.constraints.NotBlank;
import java.time.Instant;
import jdk.jfr.Timestamp;
import lombok.Setter;
import org.hibernate.annotations.CreationTimestamp;
import org.hibernate.annotations.OnDelete;
import org.hibernate.annotations.OnDeleteAction;

@Entity
@Table(name = "file_claims")
public class FileClaim {

  @Id
  @GeneratedValue(strategy = GenerationType.IDENTITY)
  private Long id;

  @Setter @NotBlank private String path;

  @CreationTimestamp
  @Column(nullable = false, name = "created_at")
  private Instant createdAt;

  @Setter
  @Timestamp
  @Column(nullable = false, name = "expires_at")
  private Instant expiresAt;

  @Setter
  @Timestamp
  @Column(name = "released_at")
  private Instant releasedAt;

  @ManyToOne(fetch = FetchType.LAZY)
  @OnDelete(action = OnDeleteAction.CASCADE)
  @JoinColumn(name = "project_id")
  private Project project;

  @ManyToOne(fetch = FetchType.LAZY)
  @OnDelete(action = OnDeleteAction.CASCADE)
  @JoinColumn(name = "user_id")
  private User user;

  @Setter
  @Enumerated(value = EnumType.STRING)
  @Column(name = "file_type")
  private FileType fileType;

  @Setter
  @Column(name = "claim_state")
  @Enumerated(value = EnumType.STRING)
  private ClaimState claimState;

  public FileClaim(
      String path,
      Instant expiresAt,
      Project project,
      User user,
      FileType fileType,
      ClaimState claimState) {
    this.path = path;
    this.expiresAt = expiresAt;
    this.project = project;
    this.user = user;
    this.fileType = fileType;
    this.claimState = claimState;
    this.createdAt = Instant.now();
    this.releasedAt = null;
  }

  protected FileClaim() {}

  public void cleanup() {
    this.project = null;
    this.user = null;
  }

  public Long getId() {
    return id;
  }

  public String getPath() {
    return path;
  }

  public Instant getCreatedAt() {
    return createdAt;
  }

  public Instant getExpiresAt() {
    return expiresAt;
  }

  public Instant getReleasedAt() {
    return releasedAt;
  }

  public Project getProject() {
    return project;
  }

  public User getUser() {
    return user;
  }

  public FileType getFileType() {
    return fileType;
  }

  public ClaimState getClaimState() {
    return claimState;
  }
}
