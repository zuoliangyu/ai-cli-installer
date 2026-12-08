import { writable, derived, get } from "svelte/store";
import type {
  ToolDescriptor,
  MirrorProbe,
  DownloadProgress,
  InstallMethod,
  InstallTaskStatus,
} from "./types";

export const tools = writable<ToolDescriptor[]>([]);
export const mirrorProbes = writable<MirrorProbe[]>([]);
/** 镜像测速是否进行中（启动时的自动测速和手动重试共用）。 */
export const mirrorProbing = writable<boolean>(false);
/** 最近一次镜像测速的错误；成功后清空。 */
export const mirrorProbeError = writable<string | null>(null);

/** 配置被其它操作改变后，让已挂载的面板重新读取，保留其筛选和分页。 */
export const fixesRevision = writable(0);
export const pathRevision = writable(0);
/** 两个工具共用 launcher 目录，PATH 写操作也共用忙状态。 */
export const pathUpdating = writable(false);
export const installTaskSync = writable({
  ready: false,
  error: null as string | null,
  notice: null as string | null,
});

/** "auto" = race all mirrors (default). Any other value = pin to that
 * mirror name; back-end refuses to fall back so the user's choice is
 * honored even when it fails. */
export const AUTO_MIRROR = "auto";

export type InstallChannel = "latest" | "stable";

/** 单个工具的安装状态。放在模块级 store 里，离开「CLI 工具」页、
 * ToolCard 被销毁后状态依然保留，切回来能看到进行中的安装和结果。 */
export interface ToolInstallState {
  /** 安装 / 重新拉取版本进行中，期间禁用安装按钮 */
  busy: boolean;
  taskId: string | null;
  taskStatus: InstallTaskStatus | null;
  /** 正在或最近一次安装使用的通道 */
  channel: InstallChannel;
  /** 用户选择的安装方式 */
  method: InstallMethod;
  /** 用户选择的下载来源（AUTO_MIRROR 或镜像名） */
  mirror: string;
  progress: DownloadProgress | null;
  message: string | null;
  error: string | null;
  /** PATH 操作结果独立于安装任务，后台进度更新不能覆盖它。 */
  pathMessage: string | null;
  pathError: string | null;
  /** 最近一次失败的安装所指定的镜像；null 表示自动模式或错误与安装无关 */
  failedMirror: string | null;
}

export const DEFAULT_INSTALL_STATE: ToolInstallState = Object.freeze({
  busy: false,
  taskId: null,
  taskStatus: null,
  channel: "latest",
  method: "native",
  mirror: AUTO_MIRROR,
  progress: null,
  message: null,
  error: null,
  pathMessage: null,
  pathError: null,
  failedMirror: null,
});

/** 按 tool_id 存储的安装状态。 */
export const installStates = writable<Record<string, ToolInstallState>>({});

/** 是否有安装任务排队或进行中。更新并重启会结束当前进程（Windows 上连同
 * Job Object 里的 npm/安装子进程一起），这时必须先等安装结束。 */
export const installActive = derived(installStates, (all) =>
  Object.values(all).some(
    // busy 覆盖「已提交、后端尚未返回任务」的窗口期
    (s) => s.busy || s.taskStatus === "queued" || s.taskStatus === "running"
  )
);

export function getInstallState(toolId: string): ToolInstallState {
  return get(installStates)[toolId] ?? DEFAULT_INSTALL_STATE;
}

export function patchInstallState(
  toolId: string,
  patch: Partial<ToolInstallState>
): void {
  installStates.update((all) => ({
    ...all,
    [toolId]: { ...(all[toolId] ?? DEFAULT_INSTALL_STATE), ...patch },
  }));
}
