use std::fs;
use std::path::Path;
use std::sync::Mutex;
use git2::Repository;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::AppState;


/// Folder and file names that make up a workspace, kept in one place so a future
/// rename touches this list instead of every module.
pub const WORKSPACE_DIR: &str = "Veridicus";
pub const DOT_DIR: &str = ".veridicus";
pub const DB_FILE: &str = "veridicus.db";
const LEGACY_WORKSPACE_DIR: &str = "CareerOS";
const LEGACY_DOT_DIR: &str = ".careeros";
const LEGACY_DB_FILE: &str = "careeros.db";

/// What a pre-rename workspace contributed on this launch, so a user whose ledger
/// changed can see where the data came from.
static LAST_LEGACY_IMPORT: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Move or merge a workspace created before the rename onto the current names,
/// carrying the SQLCipher key and database with it so existing claims still open.
/// Runs before any command, never overwrites a file the current workspace has, and
/// imports the same thing only once, so it is safe to call on every launch.
pub fn migrate_legacy_workspace() {
    if let Some(docs_dir) = dirs::document_dir() {
        migrate_workspace_in(&docs_dir);
    }
}

fn migrate_workspace_in(docs_dir: &Path) {
    let root = docs_dir.join(WORKSPACE_DIR);
    let legacy_root = docs_dir.join(LEGACY_WORKSPACE_DIR);

    // The whole legacy workspace moves when the new one does not exist yet. When the
    // rename cannot happen (a file is open, the folders are on different volumes) the
    // merge below copies across instead, so nothing is lost either way.
    if !root.exists() && legacy_root.exists() {
        let _ = fs::rename(&legacy_root, &root);
    }
    if !root.exists() {
        return;
    }

    // Names that changed inside the workspace itself.
    for (current, legacy) in [(DOT_DIR, LEGACY_DOT_DIR), (DB_FILE, LEGACY_DB_FILE)] {
        let destination = root.join(current);
        let source = root.join(legacy);
        if !destination.exists() && source.exists() {
            let _ = fs::rename(&source, &destination);
        }
    }

    // A user who ran the previous build after the rename has both folders. The current
    // one wins for every file it already has; the legacy one fills the gaps, and a
    // second launch finds the same source with nothing left to import.
    if legacy_root.exists() {
        let imported = merge_legacy_into(&legacy_root, &root);
        if !imported.is_empty() {
            record_legacy_import(&root, &imported);
            *LAST_LEGACY_IMPORT.lock().unwrap() = imported;
        }
    }
}

/// Copy what the current workspace is missing from a legacy one that still exists
/// beside it. Nothing is overwritten and nothing is deleted from the source.
fn merge_legacy_into(legacy_root: &Path, root: &Path) -> Vec<String> {
    let mut imported = Vec::new();
    copy_tree_missing(
        &legacy_root.join("applications"),
        &root.join("applications"),
        root,
        &mut imported,
    );
    for name in ["applications.csv", "daily-log.md"] {
        copy_file_missing(&legacy_root.join(name), &root.join(name), root, &mut imported);
    }
    copy_tree_missing(
        &legacy_root.join(LEGACY_DOT_DIR).join("skills"),
        &root.join(DOT_DIR).join("skills"),
        root,
        &mut imported,
    );
    // The key and its database travel as a pair: a key beside a different database
    // cannot decrypt it, so neither is imported unless both destinations are missing.
    let key = root.join(DOT_DIR).join(".db_key");
    let database = root.join(DB_FILE);
    if !key.exists() && !database.exists() {
        copy_file_missing(
            &legacy_root.join(LEGACY_DOT_DIR).join(".db_key"),
            &key,
            root,
            &mut imported,
        );
        copy_file_missing(&legacy_root.join(LEGACY_DB_FILE), &database, root, &mut imported);
    }
    imported
}

fn copy_tree_missing(source: &Path, destination: &Path, root: &Path, imported: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(source) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let target = destination.join(entry.file_name());
        if path.is_dir() {
            copy_tree_missing(&path, &target, root, imported);
        } else {
            copy_file_missing(&path, &target, root, imported);
        }
    }
}

fn copy_file_missing(source: &Path, destination: &Path, root: &Path, imported: &mut Vec<String>) {
    if !source.is_file() || destination.exists() {
        return;
    }
    if let Some(parent) = destination.parent() {
        if fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    if fs::copy(source, destination).is_ok() {
        imported.push(
            destination
                .strip_prefix(root)
                .unwrap_or(destination)
                .to_string_lossy()
                .replace('\\', "/"),
        );
    }
}

/// Note the import where the user already looks, so a ledger that suddenly has history
/// answers "where did this come from" without a support conversation.
fn record_legacy_import(root: &Path, imported: &[String]) {
    let log_path = root.join("daily-log.md");
    let mut content = fs::read_to_string(&log_path).unwrap_or_else(|_| "# Daily Log\n".to_string());
    if !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&format!(
        "\n## {} - Legacy workspace merged\n- Imported from {}: {}\n",
        chrono::Utc::now().format("%Y-%m-%d"),
        LEGACY_WORKSPACE_DIR,
        imported.join(", ")
    ));
    let _ = fs::write(&log_path, content);
}

/// Files the last launch imported from a legacy workspace, for the status command.
fn last_legacy_import() -> Vec<String> {
    LAST_LEGACY_IMPORT.lock().unwrap().clone()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkspaceStatus {
    pub root_path: String,
    pub initialized: bool,
    pub git_active: bool,
    /// Files a pre-rename workspace contributed on this launch, if any.
    #[serde(default)]
    pub imported_from_legacy: Vec<String>,
}

#[tauri::command]
pub fn initialize_workspace(state: State<'_, AppState>) -> Result<WorkspaceStatus, String> {
    migrate_legacy_workspace();

    let docs_dir = dirs::document_dir().ok_or("Failed to locate Documents folder")?;
    let workspace_root = docs_dir.join("Veridicus");

    let subdirs = vec![
        "templates",
        ".veridicus/skills",
        ".veridicus/agents",
        "master",
        "applications",
    ];

    for dir in subdirs {
        let path = workspace_root.join(dir);
        if !path.exists() {
            fs::create_dir_all(&path).map_err(|e| format!("Failed to create {:?}: {}", path, e))?;
        }
    }

    // Skill templates are the only source of generation prompts; keep them present and current.
    let _ = crate::skills::ensure_default_skill_templates(&workspace_root);

    let csv_path = workspace_root.join("applications.csv");
    if !csv_path.exists() {
        let headers = "id,date,employer,role,status,job_url,folder_path,req_id,base_resume_version,materials_version,claims_used,approved_wording,gaps_named,salary_entered,notes\n";
        fs::write(&csv_path, headers).map_err(|e| e.to_string())?;
    }

    let system_md = workspace_root.join("SYSTEM.md");
    if !system_md.exists() {
        let content = "# Master Career Context\n\n## Target Roles\n- Senior Product Manager\n\n## Tone Constraints\n- Direct, active voice, zero jargon.\n";
        fs::write(&system_md, content).map_err(|e| e.to_string())?;
    }

    let daily_log = workspace_root.join("daily-log.md");
    if !daily_log.exists() {
        let content = format!(
            "# Daily Log\n\n## {} - Veridicus Initialized\n- Workspace created\n- SQLCipher Claims Ledger initialized\n",
            chrono::Utc::now().format("%Y-%m-%d")
        );
        fs::write(&daily_log, content).map_err(|e| e.to_string())?;
    }

    let git_active = match Repository::open(&workspace_root) {
        Ok(_) => true,
        Err(_) => Repository::init(&workspace_root).is_ok(),
    };

    let db_path = workspace_root.join("veridicus.db");
    *state.db_path.lock().unwrap() = Some(db_path.to_string_lossy().into_owned());

    Ok(WorkspaceStatus {
        root_path: workspace_root.to_string_lossy().into_owned(),
        initialized: true,
        git_active,
        imported_from_legacy: last_legacy_import(),
    })
}

/// Append an activity line to the daily log without truncating earlier entries.
pub fn append_daily_log(activity: &str) -> Result<(), String> {
    let docs_dir = dirs::document_dir().ok_or("Failed to locate Documents folder")?;
    let workspace_root = docs_dir.join("Veridicus");
    fs::create_dir_all(&workspace_root)
        .map_err(|e| format!("Failed to create workspace: {}", e))?;
    let log_path = workspace_root.join("daily-log.md");

    let mut content = if log_path.exists() {
        fs::read_to_string(&log_path).map_err(|e| format!("Failed to read daily log: {}", e))?
    } else {
        "# Daily Log\n".to_string()
    };

    if !content.ends_with('\n') {
        content.push('\n');
    }

    let heading = format!("## {}", chrono::Utc::now().format("%Y-%m-%d"));
    if !content.lines().any(|line| line.trim() == heading) {
        content.push_str(&format!("\n{}\n", heading));
    }

    content.push_str(&format!(
        "- {} - {}\n",
        chrono::Local::now().format("%H:%M"),
        activity.trim()
    ));

    fs::write(&log_path, content).map_err(|e| format!("Failed to update daily log: {}", e))
}

#[derive(Serialize, Debug, Clone)]
pub struct TrustStatus {
    pub ollama_online: bool,
    pub model: Option<String>,
    pub last_commit_seconds: Option<i64>,
}

/// Quiet trust signals for the top bar: whether Ollama answers, which model is
/// selected, and how recently the workspace committed.
#[tauri::command]
pub fn get_trust_status(state: State<'_, AppState>) -> Result<TrustStatus, String> {
    let ollama_online = crate::ollama::ollama_health_check().unwrap_or(false);
    let model = crate::ollama::get_ollama_config(state)
        .ok()
        .and_then(|config| config.deep_model.or(config.fast_model));

    let last_commit_seconds = dirs::document_dir().and_then(|docs| {
        let repo = Repository::open(docs.join("Veridicus")).ok()?;
        let mut revwalk = repo.revwalk().ok()?;
        revwalk.push_head().ok()?;
        let oid = revwalk.next()?.ok()?;
        let commit = repo.find_commit(oid).ok()?;
        Some(chrono::Utc::now().timestamp() - commit.time().seconds())
    });

    Ok(TrustStatus {
        ollama_online,
        model,
        last_commit_seconds,
    })
}

#[tauri::command]
pub fn get_workspace_status(state: State<'_, AppState>) -> Result<WorkspaceStatus, String> {
    let docs_dir = dirs::document_dir().ok_or("Failed to locate Documents folder")?;
    let workspace_root = docs_dir.join("Veridicus");

    let git_active = Repository::open(&workspace_root).is_ok();

    let db_path = workspace_root.join("veridicus.db");
    *state.db_path.lock().unwrap() = Some(db_path.to_string_lossy().into_owned());

    Ok(WorkspaceStatus {
        root_path: workspace_root.to_string_lossy().into_owned(),
        initialized: workspace_root.exists(),
        git_active,
        imported_from_legacy: last_legacy_import(),
    })
}


#[cfg(test)]
mod migration_tests {
    use super::migrate_workspace_in;
    use std::fs;
    use std::path::PathBuf;

    fn docs_dir(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "veridicus-merge-{}-{}-{}",
            label,
            std::process::id(),
            nanos
        ))
    }

    #[test]
    fn a_pre_rename_workspace_moves_onto_the_new_names_with_its_key() {
        let root = std::env::temp_dir().join(format!("veridicus-migration-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let legacy = root.join("CareerOS");
        fs::create_dir_all(legacy.join(".careeros")).expect("legacy workspace");
        fs::write(legacy.join(".careeros").join(".db_key"), "00ff").expect("key");
        fs::write(legacy.join("careeros.db"), b"encrypted").expect("db");
        fs::write(legacy.join("applications.csv"), "id
").expect("csv");

        migrate_workspace_in(&root);

        let moved = root.join("Veridicus");
        assert!(!legacy.exists(), "the old folder is gone");
        assert!(moved.join(".veridicus").join(".db_key").exists(), "the key follows the database");
        assert!(moved.join("veridicus.db").exists(), "the database is renamed");
        assert!(moved.join("applications.csv").exists(), "other files come along");

        // A second launch must be a no-op rather than a second migration.
        migrate_workspace_in(&root);
        assert!(moved.join("veridicus.db").exists());
        assert!(!moved.join("careeros.db").exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn both_workspaces_present_merges_instead_of_skipping() {
        let docs = docs_dir("merge");
        let new_root = docs.join("Veridicus");
        let legacy = docs.join("CareerOS");

        // The user has already run this build once: the new workspace exists and has
        // its own ledger, log and applications folder.
        fs::create_dir_all(new_root.join("applications").join("existing"))
            .expect("new workspace");
        fs::create_dir_all(new_root.join(".veridicus")).expect("dot dir");
        fs::write(new_root.join("daily-log.md"), "# Daily Log\n").expect("new log");
        fs::write(new_root.join("veridicus.db"), b"current").expect("current db");
        fs::write(new_root.join(".veridicus").join(".db_key"), "abcd").expect("current key");

        // The pre-rename workspace is still there with the history that went missing.
        fs::create_dir_all(legacy.join("applications").join("imported")).expect("legacy apps");
        fs::write(
            legacy
                .join("applications")
                .join("imported")
                .join("cover-letter.md"),
            "letter",
        )
        .expect("legacy letter");
        fs::create_dir_all(legacy.join(".careeros").join("skills")).expect("legacy skills");
        fs::write(
            legacy.join(".careeros").join("skills").join("cover-letter.md"),
            "custom template",
        )
        .expect("custom template");
        fs::write(legacy.join("applications.csv"), "id\n").expect("legacy csv");
        fs::write(legacy.join(".careeros").join(".db_key"), "00ff").expect("legacy key");
        fs::write(legacy.join("careeros.db"), b"old").expect("legacy db");

        migrate_workspace_in(&docs);

        assert!(
            new_root
                .join("applications")
                .join("imported")
                .join("cover-letter.md")
                .exists(),
            "the missing applications are merged in"
        );
        assert!(
            new_root
                .join(".veridicus")
                .join("skills")
                .join("cover-letter.md")
                .exists(),
            "the user's customised templates come across"
        );
        assert!(new_root.join("applications.csv").exists(), "the csv is imported");
        assert_eq!(
            fs::read_to_string(new_root.join("veridicus.db")).unwrap(),
            "current",
            "the current ledger is never replaced"
        );
        assert_eq!(
            fs::read_to_string(new_root.join(".veridicus").join(".db_key")).unwrap(),
            "abcd",
            "and neither is the key that opens it"
        );
        assert!(legacy.exists(), "the legacy folder is left intact");

        let log = fs::read_to_string(new_root.join("daily-log.md")).unwrap();
        assert!(log.contains("Legacy workspace merged"), "{log}");
        assert!(
            log.contains("applications/imported/cover-letter.md"),
            "the log names what came across: {log}"
        );

        let _ = fs::remove_dir_all(&docs);
    }

    #[test]
    fn merging_twice_is_idempotent() {
        let docs = docs_dir("merge-twice");
        let new_root = docs.join("Veridicus");
        let legacy = docs.join("CareerOS");

        fs::create_dir_all(new_root.join("applications")).expect("new workspace");
        fs::write(new_root.join("daily-log.md"), "# Daily Log\n").expect("new log");
        fs::create_dir_all(legacy.join("applications").join("one")).expect("legacy apps");
        fs::write(
            legacy.join("applications").join("one").join("resume.md"),
            "resume",
        )
        .expect("legacy resume");

        migrate_workspace_in(&docs);
        let after_first = fs::read_to_string(new_root.join("daily-log.md")).expect("log");
        migrate_workspace_in(&docs);
        let after_second = fs::read_to_string(new_root.join("daily-log.md")).expect("log");

        assert_eq!(after_second, after_first, "a second launch imports nothing");
        assert_eq!(
            after_first.matches("Legacy workspace merged").count(),
            1,
            "{after_first}"
        );
        assert_eq!(
            after_first.matches("applications/one/resume.md").count(),
            1,
            "{after_first}"
        );

        let _ = fs::remove_dir_all(&docs);
    }
}
