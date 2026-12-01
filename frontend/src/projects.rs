use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Deserialize, Serialize)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    pub added_at: u64,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Preferences {
    dark: Option<bool>,
    reduced_motion: bool,
    accounts: BTreeMap<String, Vec<Project>>,
}

fn storage_dir() -> Result<PathBuf, String> {
    #[cfg(windows)]
    let root = env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let root = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    root.map(|dir| dir.join("RmvConflicts"))
        .ok_or_else(|| "Your local application data folder is unavailable.".into())
}

fn read_preferences(dir: &Path) -> Result<Preferences, String> {
    match File::open(dir.join("workspace.json")) {
        Ok(file) => serde_json::from_reader(file)
            .map_err(|e| format!("Could not read workspace settings: {e}")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(e) => Err(format!("Could not open workspace settings: {e}")),
    }
}

fn edit_preferences<T>(
    dir: &Path,
    edit: impl FnOnce(&mut Preferences) -> Result<T, String>,
) -> Result<T, String> {
    let save_error = |e: io::Error| format!("Could not save workspace settings: {e}");
    fs::create_dir_all(dir).map_err(save_error)?;
    let guard = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("workspace.lock"))
        .map_err(save_error)?;
    guard.lock().map_err(save_error)?;
    let mut data = read_preferences(dir)?;
    let result = edit(&mut data)?;
    // All writers hold the same lock. A partial write never replaces the last
    // valid file, and another open window's changes are read before each edit.
    let temp = dir.join("workspace.new");
    let mut out = BufWriter::new(File::create(&temp).map_err(save_error)?);
    serde_json::to_writer_pretty(&mut out, &data)
        .map_err(|e| format!("Could not encode workspace settings: {e}"))?;
    out.flush().map_err(save_error)?;
    out.get_ref().sync_all().map_err(save_error)?;
    drop(out);
    fs::rename(temp, dir.join("workspace.json")).map_err(save_error)?;
    Ok(result)
}

pub fn dark_preference() -> Result<bool, String> {
    Ok(read_preferences(&storage_dir()?)?.dark.unwrap_or(true))
}

pub fn save_dark_preference(dark: bool) -> Result<(), String> {
    edit_preferences(&storage_dir()?, |prefs| {
        prefs.dark = Some(dark);
        Ok(())
    })
}

pub fn reduced_motion_preference() -> Result<bool, String> {
    Ok(read_preferences(&storage_dir()?)?.reduced_motion)
}

pub fn save_reduced_motion(enabled: bool) -> Result<(), String> {
    edit_preferences(&storage_dir()?, |prefs| {
        prefs.reduced_motion = enabled;
        Ok(())
    })
}

pub struct ProjectStore {
    dir: PathBuf,
    owner: String,
    projects: Vec<Project>,
}

impl ProjectStore {
    pub fn load(email: &str) -> Result<Self, String> {
        Self::load_at(storage_dir()?, email)
    }

    fn load_at(dir: PathBuf, email: &str) -> Result<Self, String> {
        let owner = email.trim().to_ascii_lowercase();
        let projects = read_preferences(&dir)?
            .accounts
            .remove(&owner)
            .unwrap_or_default();
        Ok(Self {
            dir,
            owner,
            projects,
        })
    }

    pub fn projects(&self) -> &[Project] {
        &self.projects
    }

    pub fn activity(&self) -> impl Iterator<Item = &Project> {
        self.projects.iter().rev()
    }

    pub fn add(&mut self, path: PathBuf) -> Result<(), String> {
        if !path.is_dir() {
            return Err("Choose an existing project folder.".into());
        }
        // Keep the picker path for display (canonicalized Windows paths often
        // have a verbatim prefix); use filesystem identity to reject aliases.
        let canonical = path
            .canonicalize()
            .map_err(|e| format!("Could not open the folder: {e}"))?;
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let added_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.projects = edit_preferences(&self.dir, |prefs| {
            let list = prefs.accounts.entry(self.owner.clone()).or_default();
            if list.iter().any(|p| {
                p.path == path || p.path.canonicalize().is_ok_and(|value| value == canonical)
            }) {
                return Err("This folder is already in Projects.".into());
            }
            list.push(Project {
                name,
                path,
                added_at,
            });
            Ok(list.clone())
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separate_accounts_and_open_windows_keep_their_project_history() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "rmvconflicts-settings-{}-{unique}",
            std::process::id()
        ));
        let a = dir.join("game");
        let b = dir.join("design");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        let mut first = ProjectStore::load_at(dir.clone(), "A@example.org").unwrap();
        let mut second = ProjectStore::load_at(dir.clone(), "a@example.org").unwrap();
        first.add(a.clone()).unwrap();
        second.add(b).unwrap();
        assert!(second.add(a).is_err());
        assert_eq!(
            second
                .activity()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            ["design", "game"]
        );
        assert!(
            ProjectStore::load_at(dir.clone(), "b@example.org")
                .unwrap()
                .projects()
                .is_empty()
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
