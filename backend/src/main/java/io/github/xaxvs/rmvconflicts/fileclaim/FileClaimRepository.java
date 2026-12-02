package io.github.xaxvs.rmvconflicts.fileclaim;

import io.github.xaxvs.rmvconflicts.project.Project;
import io.github.xaxvs.rmvconflicts.user.User;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.JpaSpecificationExecutor;

public interface FileClaimRepository
    extends JpaRepository<FileClaim, Long>, JpaSpecificationExecutor<FileClaim> {

  void deleteAllByProject(Project project);

  void deleteAllByUserAndProject(User user, Project project);
}
