//! Tauri-mode transport. Calls the Rust commands registered in
//! `src-tauri/src/lib.rs` through `invoke()`. Install progress comes from
//! polling the install-task snapshot (see `../installTasks.ts`).
//! Store 写入统一在 `../api.ts`，这里只负责传输。

import { invoke } from "@tauri-apps/api/core";
import type {
  ApiTransport,
  ToolDescriptor,
  InstallTask,
  InstallTaskSnapshot,
  MirrorProbe,
  PathStatus,
  NodeInfo,
  Fix,
  ApplyFixReport,
  RemoveFixReport,
  LogChunk,
} from "../types";

export const tauriApi: ApiTransport = {
  listTools: () => invoke<ToolDescriptor[]>("list_tools"),

  probeMirrors: () => invoke<MirrorProbe[]>("probe_mirrors"),

  startInstallTask: (toolId, channel, method, mirror) =>
    invoke<InstallTask>("start_install_task", { toolId, channel, method, mirror }),

  listInstallTasks: () => invoke<InstallTaskSnapshot>("list_install_tasks"),

  detectNode: () => invoke<NodeInfo>("detect_node"),

  listFixes: () => invoke<Fix[]>("list_fixes"),

  applyFixes: (fixIds) => invoke<ApplyFixReport>("apply_fixes", { fixIds }),

  removeFixes: (fixIds) => invoke<RemoveFixReport>("remove_fixes", { fixIds }),

  openPath: async (path) => {
    await invoke<void>("open_path", { path });
  },

  checkPathStatus: (toolId) => invoke<PathStatus>("check_path_status", { toolId }),

  addToPath: async (toolId, scope) => {
    await invoke<void>("add_to_path", { toolId, scope });
  },

  removeFromPath: async (toolId, scope) => {
    await invoke<void>("remove_from_path", { toolId, scope });
  },

  getLogs: (since) => invoke<LogChunk>("get_logs", { since }),
};
