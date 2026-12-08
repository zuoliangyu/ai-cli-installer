//! Unix PATH manipulation via shell rc file marker blocks.
//!
//! v0.0.2 limitation: writes to user-level rc files only. System-wide /etc edits
//! need sudo, which is awkward to elevate from a Tauri GUI without a custom
//! askpass — deferred to v0.0.3.
//!
//! Marker block makes the edit reversible and idempotent:
//!
//! ```text
//! # >>> ai-cli-installer (PATH) >>>
//! export PATH="$HOME/.local/bin:$PATH"
//! # <<< ai-cli-installer (PATH) <<<
//! ```
//!
//! The string logic (which rc files, how to add / strip the block) lives in
//! `rc_block.rs` so it's unit-tested on every platform.

use std::path::{Path, PathBuf};

use super::rc_block::{self, Strip};
use super::{PathScope, PathStatus};
use crate::error::{AppError, Result};

fn rc_files(shell: Option<&str>) -> Result<Vec<PathBuf>> {
    let home = dirs::home_dir().ok_or_else(|| AppError::Other("no home dir".into()))?;
    let xdg_config_home = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    Ok(rc_block::rc_targets(
        &home,
        shell,
        cfg!(target_os = "macos"),
        xdg_config_home.as_deref(),
        |p| p.exists(),
    ))
}

pub async fn status(dir: &Path) -> Result<PathStatus> {
    let dir_str = dir.to_string_lossy().to_string();

    let shell = std::env::var("SHELL").ok();
    // Fish only reads its own snippet; an old .profile marker doesn't count.
    let in_user_path = rc_files(shell.as_deref())?.iter().any(|p| {
        // Lossy is fine for detection (the markers are ASCII); a non-UTF-8
        // comment elsewhere in the file must not hide our block.
        std::fs::read(p)
            .map(|b| {
                let s = String::from_utf8_lossy(&b);
                matches!(
                    rc_block::strip_marker_block(crate::config_file::strip_bom(&s)),
                    Strip::Removed(_)
                )
            })
            .unwrap_or(false)
    });

    // We don't try to detect /etc edits for v0.0.2. Mark system_path = false
    // so UI can prompt for system add (deferred) without misleading "already in".
    let in_system_path = false;

    // Effective: in current process PATH
    let effective = in_user_path
        || std::env::var("PATH")
            .map(|p| p.split(':').any(|s| s.trim() == dir_str))
            .unwrap_or(false);

    Ok(PathStatus {
        dir: dir_str,
        in_user_path,
        in_system_path,
        effective,
    })
}

pub async fn add(dir: &Path, scope: PathScope) -> Result<()> {
    if matches!(scope, PathScope::System) {
        return Err(AppError::Other(
            "Linux/macOS 系统 PATH 写入需要 sudo，v0.0.2 暂未实现。请手动编辑 /etc/profile.d/。"
                .into(),
        ));
    }
    let shell = std::env::var("SHELL").ok();
    let block = rc_block::path_block(&dir.to_string_lossy(), shell.as_deref());
    // Keep going past a file we refuse to touch (e.g. not UTF-8) so the
    // other shells still get the block, then report what was skipped.
    let mut failed: Vec<String> = Vec::new();
    for rc in rc_files(shell.as_deref())? {
        // Read + append + write happens under the config lock in one go.
        if let Err(e) = crate::config_file::update_with_backup(&rc, |existing| {
            rc_block::append_block(existing.unwrap_or(""), &block)
                .map(|updated| updated.map(String::into_bytes))
        }) {
            failed.push(format!("{}: {}", rc.display(), e));
        }
    }
    if !failed.is_empty() {
        return Err(AppError::Other(format!(
            "以下文件未能写入 PATH：\n{}",
            failed.join("\n")
        )));
    }
    Ok(())
}

pub async fn remove(dir: &Path, scope: PathScope) -> Result<()> {
    if matches!(scope, PathScope::System) {
        return Err(AppError::Other(
            "Linux/macOS 系统 PATH 移除需要 sudo，v0.0.2 暂未实现。".into(),
        ));
    }
    let _ = dir; // signature parity with windows
    let mut incomplete: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    let shell = std::env::var("SHELL").ok();
    for rc in rc_files(shell.as_deref())? {
        // Only files that actually carry our marker need a rewrite; checking
        // first (lossily — markers are ASCII) keeps an unrelated non-UTF-8
        // rc file from failing the whole removal.
        let has_marker = std::fs::read(&rc)
            .map(|b| String::from_utf8_lossy(&b).contains(rc_block::MARKER_BEGIN))
            .unwrap_or(false);
        if !has_marker {
            continue;
        }
        let result = crate::config_file::update_with_backup(&rc, |content| {
            Ok::<_, std::io::Error>(match content.map(rc_block::strip_marker_block) {
                Some(Strip::Removed(new)) => Some(new.into_bytes()),
                Some(Strip::Incomplete) => {
                    tracing::warn!(
                        "{}: begin marker without end marker; left untouched",
                        rc.display()
                    );
                    incomplete.push(rc.display().to_string());
                    None
                }
                Some(Strip::NotFound) | None => None,
            })
        });
        if let Err(e) = result {
            failed.push(format!("{}: {}", rc.display(), e));
        }
    }
    if !failed.is_empty() {
        return Err(AppError::Other(format!(
            "以下文件未能移除 PATH 标记块：\n{}",
            failed.join("\n")
        )));
    }
    if !incomplete.is_empty() {
        return Err(AppError::Other(format!(
            "以下文件中的 PATH 标记块缺少结束标记，为避免误删你的配置未做修改，请手动删除：{}",
            incomplete.join("、")
        )));
    }
    Ok(())
}
