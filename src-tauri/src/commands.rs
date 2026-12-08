//! Thin Tauri command shell. Every command delegates to `installer_core` and
//! merely adapts Tauri-specific concerns: IPC argument decoding (camelCase
//! JSON ↔ Rust snake_case) and `Result<T, AppError>` serialization. Install
//! progress is read by polling `list_install_tasks`.

use std::sync::Arc;
use tauri::State;

use installer_core::env_manager::{PathScope, PathStatus};
use installer_core::fixes::{ApplyReport, Fix, RemoveReport};
use installer_core::install_tasks::{InstallTask, TaskSnapshot};
use installer_core::mirrors::{MirrorList, MirrorProbe};
use installer_core::npm_installer::NodeInfo;
use installer_core::tools::{InstallMethod, ToolDescriptor};
use installer_core::{app_state, AppState, Result};

use crate::log_buffer::{LogBuffer, LogChunk};

#[tauri::command]
pub async fn list_tools(state: State<'_, Arc<AppState>>) -> Result<Vec<ToolDescriptor>> {
    app_state::list_tools(&state).await
}

#[tauri::command]
pub async fn list_mirrors(state: State<'_, Arc<AppState>>) -> Result<MirrorList> {
    app_state::list_mirrors(&state).await
}

#[tauri::command]
pub async fn probe_mirrors(state: State<'_, Arc<AppState>>) -> Result<Vec<MirrorProbe>> {
    app_state::probe_mirrors(&state).await
}

#[tauri::command]
pub fn list_install_tasks(state: State<'_, Arc<AppState>>) -> TaskSnapshot {
    app_state::list_install_tasks(&state)
}

#[tauri::command]
pub async fn start_install_task(
    state: State<'_, Arc<AppState>>,
    tool_id: String,
    channel: Option<String>,
    method: Option<InstallMethod>,
    mirror: Option<String>,
) -> Result<InstallTask> {
    app_state::start_install_task(&state, tool_id, channel, method, mirror)
}

#[tauri::command]
pub async fn detect_node() -> Result<NodeInfo> {
    app_state::detect_node().await
}

#[tauri::command]
pub async fn list_fixes(state: State<'_, Arc<AppState>>) -> Result<Vec<Fix>> {
    app_state::list_fixes(&state).await
}

#[tauri::command]
pub async fn apply_fixes(
    state: State<'_, Arc<AppState>>,
    fix_ids: Vec<String>,
) -> Result<ApplyReport> {
    app_state::apply_fixes(&state, &fix_ids).await
}

#[tauri::command]
pub async fn remove_fixes(
    state: State<'_, Arc<AppState>>,
    fix_ids: Vec<String>,
) -> Result<RemoveReport> {
    app_state::remove_fixes(&state, &fix_ids).await
}

#[tauri::command]
pub async fn open_path(path: String) -> Result<()> {
    app_state::open_path(&path)
}

#[tauri::command]
pub async fn check_path_status(tool_id: String) -> Result<PathStatus> {
    app_state::check_path_status(&tool_id).await
}

#[tauri::command]
pub async fn add_to_path(tool_id: String, scope: Option<PathScope>) -> Result<()> {
    app_state::add_to_path(&tool_id, scope.unwrap_or_default()).await
}

#[tauri::command]
pub async fn remove_from_path(tool_id: String, scope: Option<PathScope>) -> Result<()> {
    app_state::remove_from_path(&tool_id, scope.unwrap_or_default()).await
}

#[tauri::command]
pub async fn get_logs(state: State<'_, LogBuffer>, since: Option<u64>) -> Result<LogChunk> {
    Ok(state.since(since))
}
