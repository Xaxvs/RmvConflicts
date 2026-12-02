package io.github.xaxvs.rmvconflicts.user;

import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.JpaSpecificationExecutor;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

public interface UserRepository extends JpaRepository<User, Long>, JpaSpecificationExecutor<User> {
  boolean existsByEmail(String email);

  boolean existsByUsername(String username);

  @Query(value = "select 1 from pg_advisory_xact_lock(:keySpace, hashtext(:value))", nativeQuery = true)
  int lockRegistrationKey(@Param("keySpace") int keySpace, @Param("value") String value);
}
