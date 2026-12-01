# RmvConflicts

The Windows client runs on GPUI and GPUI Kit. Sign in or create an account to open a minimal welcome screen with a sign-out button. Edit `frontend/src/landing.rs` to design the signed-in page.

## Download the desktop app

Once the operator has deployed the release, open the [Windows downloads page](https://api.xaxvs.dev/desktop/download). Choose **Windows x64** for an Intel or AMD PC, or **Windows ARM64** for an Arm-based PC. Open the executable, choose **Create Account**, and enter your username, email and password. The app signs you in and saves the session token in Windows Credential Manager.

## Build the Windows release

On the build machine, install rustup with Cargo (the project pins Rust 1.100.1), Visual Studio C++ build tools for **both x64 and ARM64**, the Windows SDK, Maven and JDK 25. Set `JAVA_HOME` to the JDK used by Maven. Run these commands from the source project root.

```powershell
rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc
.\Build-WindowsRelease.ps1
```

The script uses the locked Rust dependencies to build both executables. It copies them into `backend/src/main/resources/desktop-downloads`, runs the standalone download controller tests, packages Spring Boot, and checks the SHA-256 hash of each embedded executable against its Cargo build. The release JAR is `backend/target/backend-0.0.1-SNAPSHOT.jar`.

## Publish the release

1. On the API laptop, run the release JAR with JDK 25 and the existing Spring service configuration. Use the PostgreSQL connection for the database PC, including `SPRING_DATASOURCE_URL`, `SPRING_DATASOURCE_USERNAME` and `DATABASE_PASSWORD`. Use the existing `JWT_SECRET` across deployments. For a fresh setup, the database is `rmv_conflicts`, the default role is `rmv_conflicts_app`, and the JWT signing key is a Base64-encoded random value of at least 32 bytes.
2. Run the Spring service on port 8080, with the tunnel on that laptop routing `api.xaxvs.dev` to `http://localhost:8080`. Start the JAR from the project root in a terminal that has the service environment.

   ```powershell
   java -jar .\backend\target\backend-0.0.1-SNAPSHOT.jar
   ```

3. In Zero Trust **Access controls → Applications**, add a separate self-hosted application with public hostname `api.xaxvs.dev` and **Path** `desktop`. Attach a **Bypass** policy with **Include → Everyone** to this path-scoped application. The more-specific application covers the desktop endpoints. Keep the hostname-wide Access policies on the parent application. [Cloudflare application paths](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/app-paths/)
4. From a browser without a Cloudflare session, open the download link above and check both Windows download links. An anonymous request to `GET /desktop/me` should return HTTP 401 from the API. Once both checks pass, share the download page.

| Route | Access |
| --- | --- |
| `GET /desktop/download` | Public download page |
| `GET /desktop/download/windows-x64.exe`, `GET /desktop/download/windows-arm64.exe` | Public Windows executables |
| `POST /desktop/register`, `POST /desktop/login` | Public signup and sign-in |
| `GET /desktop/me` | Current user, authenticated with a RmvConflicts bearer token |

Spring serves the executables embedded in the release JAR by default. To use an external release directory, set `RMVCONFLICTS_DOWNLOAD_DIR` on the server to a directory containing `windows-x64.exe` and `windows-arm64.exe`.

## Local development

Start the backend with its normal database and JWT environment.

```powershell
mvn -pl backend spring-boot:run
```

On the same machine, run `Run-Local.cmd` to start the desktop client against `http://localhost:8080`. You can also set `RMVCONFLICTS_API_URL` before starting Cargo.

```powershell
$env:RMVCONFLICTS_API_URL = 'http://localhost:8080'
cargo run --locked --manifest-path frontend/Cargo.toml
```
