//! Web-mode transport. Hits the Axum HTTP routes exposed by `installer-web`;
//! install progress comes from polling the install-task snapshot (see
//! `../installTasks.ts`). 与 `tauriApi.ts` 一样实现 `ApiTransport`，由
//! `../api.ts` 在运行时选择；store 写入统一在 `../api.ts`，这里只负责传输。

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

const API_ORIGIN = ""; // same-origin
const TOKEN_STORAGE_KEY = "installer_access_token";

/** 服务端打印的链接把令牌放在 `#token=`：片段不会随请求发给服务器，
 * 因此不会出现在反向代理的访问日志里。旧版链接用的 `?token=` 仍然兼容。
 * 读到后立即从地址栏移除，并只保存在当前标签页的 sessionStorage。 */
const ACCESS_TOKEN = (() => {
  const url = new URL(window.location.href);
  const hash = new URLSearchParams(url.hash.replace(/^#/, ""));
  const fromUrl = hash.get("token") ?? url.searchParams.get("token");
  if (fromUrl) {
    try {
      sessionStorage.setItem(TOKEN_STORAGE_KEY, fromUrl);
    } catch {
      // The current page still keeps the in-memory token when storage is disabled.
    }
    url.searchParams.delete("token");
    hash.delete("token");
    const rest = hash.toString();
    history.replaceState(null, "", `${url.pathname}${url.search}${rest ? `#${rest}` : ""}`);
    return fromUrl;
  }
  try {
    return sessionStorage.getItem(TOKEN_STORAGE_KEY);
  } catch {
    return null;
  }
})();

function requestHeaders(json = false): Record<string, string> {
  return {
    ...(json ? { "Content-Type": "application/json" } : {}),
    ...(ACCESS_TOKEN ? { Authorization: `Bearer ${ACCESS_TOKEN}` } : {}),
  };
}

async function responseError(resp: Response): Promise<Error> {
  if (resp.status === 401) {
    return new Error("访问未授权，请使用服务端打印的带令牌链接（…/#token=访问令牌）重新打开页面");
  }
  if (resp.status === 429) {
    return new Error("令牌校验失败次数过多，请稍后再试");
  }
  const text = (await resp.text().catch(() => "")).trim();
  return new Error(text || `${resp.status} ${resp.statusText}`.trim());
}

async function get<T>(path: string, query?: Record<string, string>, signal?: AbortSignal): Promise<T> {
  const url = new URL(`${API_ORIGIN}${path}`, window.location.origin);
  if (query) {
    for (const [k, v] of Object.entries(query)) url.searchParams.set(k, v);
  }
  const resp = await fetch(url, { method: "GET", headers: requestHeaders(), signal });
  if (!resp.ok) throw await responseError(resp);
  return resp.json() as Promise<T>;
}

async function post<T>(path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
  const resp = await fetch(`${API_ORIGIN}${path}`, {
    method: "POST",
    headers: requestHeaders(true),
    body: body === undefined ? undefined : JSON.stringify(body),
    signal,
  });
  if (!resp.ok) throw await responseError(resp);
  if (resp.status === 204) return undefined as T;
  return resp.json() as Promise<T>;
}

async function taskRequest<T>(request: (signal: AbortSignal) => Promise<T>): Promise<T> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 10_000);
  try {
    return await request(controller.signal);
  } finally {
    clearTimeout(timer);
  }
}

export const webApi: ApiTransport = {
  listTools: () => get<ToolDescriptor[]>("/api/tools"),

  probeMirrors: () => post<MirrorProbe[]>("/api/mirrors/probe"),

  startInstallTask: (toolId, channel, method, mirror) =>
    taskRequest((signal) =>
      post<InstallTask>("/api/install-tasks", { toolId, channel, method, mirror }, signal)
    ),

  listInstallTasks: () =>
    taskRequest((signal) => get<InstallTaskSnapshot>("/api/install-tasks", undefined, signal)),

  detectNode: () => get<NodeInfo>("/api/node"),

  listFixes: () => get<Fix[]>("/api/fixes"),

  applyFixes: (fixIds) => post<ApplyFixReport>("/api/fixes/apply", { fixIds }),

  removeFixes: (fixIds) => post<RemoveFixReport>("/api/fixes/remove", { fixIds }),

  // 文件在运行 Web 服务的机器上，用它的默认程序打开对浏览器这边没有意义；
  // 服务端也不再提供这个接口，界面在 Web 模式下只展示路径。
  openPath: async () => {
    throw new Error("Web 模式不支持打开服务端文件");
  },

  checkPathStatus: (toolId) => get<PathStatus>("/api/path/status", { toolId }),

  addToPath: async (toolId, scope) => {
    await post<void>("/api/path/add", { toolId, scope });
  },

  removeFromPath: async (toolId, scope) => {
    await post<void>("/api/path/remove", { toolId, scope });
  },

  getLogs: (since) =>
    get<LogChunk>("/api/logs", since === null ? undefined : { since: String(since) }),
};
