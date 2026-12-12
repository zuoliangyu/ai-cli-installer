# Changelog

本项目所有重要变更记录。遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 格式，版本号遵循 [SemVer](https://semver.org/lang/zh-CN/spec/v2.0.0.html)。

## [Unreleased]

## [0.8.1] - 2026-12-12

紧急修复 v0.8.0 桌面安装包无法使用的问题。

> **v0.8.0 桌面版用户请手动下载本版覆盖安装**：v0.8.0 的桌面版被打入了 Web 版前端，自动更新检查同样失效，无法通过应用内更新升级到本版。Web 版（installer-web）不受影响。

### 修复

- 桌面端启动即显示"初始化失败：Unexpected token '<', "<!DOCTYPE "... is not valid JSON"、镜像测速失败、无法检查更新。原因是 v0.8.0 发布流程在 tauri-action 之外单独执行 `npm run build`，构建时缺少 `TAURI_ENV_PLATFORM`，前端被编译成 Web 模式，向 `/api/*` 发请求并拿到 `index.html`。

### 变更

- 新增 `npm run build:tauri`（`vite build --mode tauri`），显式构建桌面前端；`tauri build` 的 `beforeBuildCommand` 与发布流程都改用它，`npm run build` / `build:web` 仍产出 Web 版前端。
- 发布流程在打包前校验 `dist/` 是桌面模式产物（包含 Tauri 命令、不含 `/api/tools`），否则中止发布。

## [0.8.0] - 2026-12-08

本版根据一次全面代码审查做安全与稳定性加固，覆盖发布流程、核心安装逻辑、Web 服务和前端。

### 移除

- Web：未使用的 `/api/tools/install`、`/ws/progress`、`/api/open-path` 接口；Tauri：未使用的 `install_tool` 命令和 `download-progress` 事件。安装统一走安装任务接口（`/api/install-tasks` / `start_install_task`）。

### 安全

- 发布流程：预发布 tag（`vX.Y.Z-beta.1` 等）发布为 pre-release 且不标 Latest；手动重跑旧 tag 不会抢走 Latest，避免自动更新把用户推到测试版或旧版。已发布的 release 拒绝原地重建。
- 发布流程：权限按 job 收窄，构建 job 只读；第三方 Action 固定到提交 SHA；checkout 不保留凭据；前端在不含更新签名私钥的步骤中构建。
- 远程下发的配置修复只能使用内置定义中的取值，不能再把 `disableSkillShellExecution` 等安全开关改回关闭，或改写 `defaultShell`。
- 安装通道只接受 `latest` / `stable`，不再把任意字符串拼进下载地址和版本缓存。
- 桌面端"打开配置文件"只接受修复项写入的两个配置文件，不再规范化任意路径（避免探测路径是否存在、Windows UNC 路径触发 SMB 连接）。
- Web：启动链接改为 `#token=`，令牌不再进入反向代理访问日志；令牌校验失败按来源地址限速；显式配置的令牌在本机监听时也要求至少 16 位且不能过于简单；后台任务异常不再把内部信息返回给客户端。

### 修复

- 安装任务进行中禁用"更新并重启"，避免重启中断 npm 全局安装。
- Windows：`cmd /c` 调用改为通过环境变量传参，用户目录含 `&`、`%`、`^`、括号时 npm 安装和版本核验不再失败。
- Windows：`where` 结果跳过无扩展名的 npm sh 脚本，安装诊断能正确识别 PATH 上生效的 npm 安装。
- 非 UTF-8 编码的 shell 配置文件拒绝改写，不再被替换成乱码；带 BOM 的 JSON 配置可以正常读取和修改。
- 应用配置修复时保留原有键顺序。
- 桌面端与 Web 端同时写同一配置文件时用跨进程文件锁串行化；版本缓存使用唯一临时文件。
- 断点续传时重连失败不再丢弃已下载部分；换镜像后从断点继续。
- 进程异常退出遗留的下载暂存目录在 24 小时后由下一次安装清理。
- Web：以 `127.0.0.2` 等其他回环地址或 `::` 监听时，打印的链接可以直接打开。
- Web 模式下配置修复只显示写入的文件路径，不再尝试在服务端打开文件。

## [0.7.0] - 2026-11-15

本版重点完善安装任务恢复、下载与进程管理、配置写入和跨进程协调，并补充 Docker Linux 真实安装与 Web 验证。

### 安全

- 配置临时文件独占创建，Unix 从创建时即使用受限权限；Windows 原子替换失败保留原文件，不再截断重写。保留悬空配置链接并拒绝循环链接。
- Vite 升级至 8.3.8，修复开发服务器相关安全公告，并同步锁文件。

### 修复

- 安装任务轮询保留独立的 PATH 操作反馈，后端重启后拒绝旧进程迟到的提交响应。
- fish PATH 改写独立的 `conf.d` 配置并支持 `XDG_CONFIG_HOME`；POSIX/fish 路径安全转义，重新添加时更新完整管理块，残缺管理块拒绝修改。
- 桌面窗口保存并恢复尺寸、位置及最大化状态；显示器已断开时不恢复到屏幕外的位置。
- Windows 提权启动失败或取消 UAC 时明确返回失败，保留管理员子进程的退出码，不再误报 PATH 修改成功。
- 子进程使用 Windows Job / Unix 进程组管理，超时和取消时清理后代进程，避免遗留 npm 进程继续占用安装文件。
- npm 安装后从本次 npm 全局目录的命令入口核验版本，拒绝版本不符或不可运行的安装，避免误报旧 Native 版本。
- 修正手动下载入口的最新版本链接、Web 版本号显示，以及安装后的终端命令提示。
- 下载改用响应头和空闲超时，持续传输的大文件不再被 60 秒总时限中断；版本和 manifest 元数据仍保留总时限。
- npm 安装不再继承隐藏的 Native 镜像选择；配置修复页在重新进入及安装后刷新，PATH 操作同步刷新两张工具卡和诊断状态。

### 改进

- 新增 Docker Linux 隔离验证环境，覆盖 core/Web 测试、前端构建、Native/npm 真实安装、shell PATH 和 Web 任务恢复，并保留日志、结果及截图。
- 桌面端与 Web 服务增加同用户跨进程安装/诊断锁，等待最多 30 秒，进程退出自动释放；阻塞部署结束前持续持锁。
- Native 与 npm 下载使用各自独立的暂存目录，在成功、失败和取消后清理；阻塞复制或解压结束前保留目录，避免取消时误删仍在读取的文件。
- 新增双端共享的后台安装任务队列、任务 ID 与状态查询，刷新和断线后恢复进度，同工具活动任务去重，完成历史保留 20 条；前端快照轮询替代不区分任务的进度订阅。
- 最低 Rust 版本统一为 1.90，补齐 Node engines 约束；Linux CI 验证最低 Rust 版本并使用锁文件，Clippy 警告视为失败。
- 自动下载按最近 10 分钟的成功记录与测速结果排序，失败源后移；手动指定来源和 manifest 信任校验规则保持一致。

### 验证

- 本版功能代码在版本号调整前完成 Docker Linux 验证：core 86 项、Web 13 项、前端 12 项测试通过，Web 前后端构建通过。
- Claude Code / Codex 的 Native 与 npm 四条真实安装路线通过，另覆盖 Codex Native 重复安装及 bash、zsh、fish PATH 实际生效。
- Chromium 验证真实安装、双击去重、刷新恢复及安装诊断更新；模拟 API 验证失败重试、断线恢复和后端重启提示。完整环境、证据与未覆盖范围见[测试报告](tests/docker/RESULTS-2026-11-15.md)。

## [0.6.0] - 2026-10-05

### 安全

- Web 模式未设置令牌时自动生成随机令牌，并校验 Host 白名单（新增 `--allowed-host` / `INSTALLER_ALLOWED_HOSTS`）与跨源 Origin，防御 DNS rebinding；静态页增加 CSP、`X-Frame-Options` 等安全头。
- 桌面端启用严格 CSP，精简 capabilities，外链打开由 shell 插件改为 opener 插件并限定 http/https/mailto。
- 远程 `fixes.json` 只能修改内置定义中已有的配置项，`hooks` / `apiKeyHelper` / `env` 等敏感键必须与内置值一致；安装后自动应用只使用内置定义。
- manifest 优先从官方 / GitHub 直连获取，仅能走代理时要求两个不同代理结果一致；来自网络的文件名与版本号统一校验，阻止路径穿越；下载按 manifest 大小限制写入量。

### 修复

- 安装二进制改为写临时文件后原子替换，Windows 上正在运行的旧版本先改名为 `.old`，不再出现 `os error 32` / ETXTBSY 或残留半截文件。
- 所有子进程增加超时与 `kill_on_drop`，npm 卡住时不再拖死整个应用；安装进行中刷新工具列表直接返回缓存。
- 配置文件读-改-写整体加锁并原子写入，内容未变化时不写入，备份只保留最近 5 份。
- 原生安装校验失败会换下一个镜像；npmmirror 回退安装改为指定版本，不再装成 latest；支持 musl 平台包。
- Windows 修改 PATH 时保留 `%USERPROFILE%` 等可展开变量；Unix 按 `$SHELL` 选择 rc 文件，结束标记缺失时不再误删内容。
- macOS / Linux 从图形界面启动时从登录 shell 补全 PATH，可找到 Homebrew / nvm 安装的 node 与 npm。
- Web 模式安装改为后台任务，关闭或刷新页面不会中断安装；WebSocket 增加心跳，前端断线自动重连。
- Web 模式启动时镜像测速请求方法错误导致始终失败的问题。
- 安装状态与进度移入全局 store，切换页面后不再丢失进度或允许重复安装；进度订阅全局共用一个连接。
- 日志页改为增量拉取，页面隐藏时暂停轮询；深色模式启动不再闪白。

### 变更

- 前端依赖升级：Vite 8、Tailwind CSS 4、TypeScript 6、vite-plugin-svelte 7；Rust 依赖升级：reqwest 0.13、thiserror 2、dirs 7、sha2 0.11、zstd 0.14；Tauri 前后端统一为 2.12。
- 最低 Rust 版本改为 1.80；macOS 最低系统版本 13.3。
- release 构建启用 LTO 与 strip；发布流程校验版本一致性、签名缺失时失败，并新增 Intel Mac 构建。
- 新增 PR 检查、CodeQL 工作流以及 PR / Issue 模板。

## [0.5.3] - 2026-07-16

### 修复

- 串行化 CLI 安装与安装诊断，避免并发点击安装时多个任务争用同一下载文件或 Windows 可执行文件并触发 `os error 32`；后续安装会等待当前操作完成。

## [0.5.2] - 2026-07-16

### 移除

- 移除中转预设页面、Claude 配置写入接口及 cc-switch SQLite 同步。

## [0.5.1] - 2026-07-10

### 修复

- Vite 开发服务器忽略 Cargo workspace 的 `target/` 目录，避免 Windows 下 Rust 编译产物被占用时触发 `EBUSY` 并中断 `tauri dev`。

### 安全

- Web 服务移除宽松 CORS；绑定非回环地址时强制使用访问令牌，API 与下载进度 WebSocket 均校验令牌。
- 配置修复、中转预设与 Unix PATH 修改前生成 `.bak*` 递增备份，避免覆盖或撤销时丢失原配置。
- 更新 Svelte/devalue 锁定版本，运行时依赖审计降为 0 漏洞。

### 改进

- 配置修复页改为首次进入时加载，新增关键词搜索、无结果提示、清空选择和写入确认。
- 桌面/Web 外部链接统一适配；Web 模式不再展示无日志来源的开发者日志入口。
- PATH 默认写入用户范围，Linux/macOS 不再因请求系统 PATH 而必然失败。
- 预设弹窗支持 Escape、自动聚焦和焦点恢复；补齐关键状态、进度和图标按钮的无障碍语义。
- 移除会被自动刷新恢复的“清除日志显示”、重复 GitHub 入口和启动更新强制弹窗。

## [0.5.0] - 2026-06-04

### 下载断点续传 + 同镜像重试 + body 空闲超时

用户反馈：二进制「本来快下好了，然后又突然换线路重新下载」，进度条归零重来。复盘根因在 `downloader::download_to_file`——`send_with_timeout` 只给「拿响应头」阶段加了 8s 超时，body stream 是无超时裸跑的（v0.4.1 的注释明确写了「不打断慢网络下的大文件」）。问题是免费 GH 代理（gh-proxy.com / ghfast.top / fastgit.cc 等）有个通病：大文件下到**尾部**容易被代理主动断流，此时 `stream.next()` 返回 `Some(Err(..))`，`chunk?` 把错误抛出去 → 外层 `claude_code.rs` / `codex.rs` 的换镜像 for 循环把 partial 文件删掉 → 跳到下一条线**从第 0 字节重下**。三个缺口：没有同镜像重试、没有断点续传、body 卡住不动时（连上但不发数据）反而永远不切。这版把三件事全部内聚进 `download_to_file` 一个函数，两个工具的外层换镜像循环一行没动——它们现在只在某条线真正重试耗尽后才切线。

### 修复

- **`downloader::download_to_file` 重写为带续传的重试循环**（`crates/installer-core/src/downloader.rs`）：
  - **断点续传**：流中断后用 `Range: bytes=N-` 重连。服务器回 `206 Partial Content` 就 `OpenOptions::append` 续写、保留已下部分；服务器忽略 Range 回 `200` 就透明降级、`File::create` 截断从 0 重来。`total` 进度按「已下 + 剩余」还原成完整文件大小，进度条不会因 206 的 Content-Length 是剩余长度而错乱
  - **同镜像重试**：同一条线最多 `MAX_ATTEMPTS = 4` 次，递增退避（`300ms × attempt`）。但**只在本轮有进度时才续传重试**（`downloaded > 0`）——某条线 0 字节就掉线判定为死线，立刻 return 交还外层换下一个镜像，不在死线上耗时间
  - **body 空闲超时**：每个 chunk 读取包 `BODY_IDLE_TIMEOUT = 30s`（`tokio::time::timeout(.., stream.next())`），连上但闷着不发数据的代理会被判死并触发续传，补上「卡住不动也不切」的另一半
  - 连接级失败（`send()` 报错 / 拿响应头超时）直接 return，不在不可达镜像上烧重试次数

### 改动

- **npm 路径接入同一套续传逻辑**（`crates/installer-core/src/npm_installer.rs::download_asset`）：原来走 `send_with_timeout` + `resp.bytes()` 一次性读进内存、断流即失败换线；现在路由进 `download_to_file`（配 `noop_progress`，npm tarball 无 UI 进度条），`.tgz` 下到尾部断流也能在同一代理上续传而非换线重来

### 内部

- `send_with_timeout` 保留不变，仍供 `fetch_npm_manifest` 等「小 JSON 一次性读」的调用方使用
- 外层换镜像循环（`claude_code.rs` / `codex.rs::install_native`）签名与逻辑零改动——续传/重试对它们透明，只是「单镜像失败」的语义从「掉一次就弃」变成「重试耗尽才弃」

## [0.4.2] - 2026-05-25

### Claude Code native 安装 self-install 失败兜底

v0.4.1 已经把 mirror 链路上的 timeout 全部补齐，但用户反馈安装最后一步仍然会失败：UI 显示 `Failed to fetch version from https://downloads.claude.ai/claude-code-releases/la... ECONNREFUSED · Try running with --force to override checks`。复盘发现是 claude.exe 自身回归——我们调用的 `claude install latest --force` 里，`--force` 不再 bypass bootstrap 自己回连 `downloads.claude.ai` 做的版本预检（见 claude-code issue [#13498](https://github.com/anthropics/claude-code/issues/13498) / [#13981](https://github.com/anthropics/claude-code/issues/13981) / [#51733](https://github.com/anthropics/claude-code/issues/51733)），错误信息里"建议加 --force"的提示在我们已经带了 `--force` 的情况下还出现，正是这个回归的指纹。我们 mirror 上下载下来的二进制本身就是终态可执行文件（`upstream::PlatformEntry` 注释："For Claude Code: `binary` IS the executable"），self-install 那一步其实只是"复制 + 联网 check"，所以这版加 fallback：能联通官方就走官方，不能联通就直接把二进制复制到 `~/.local/bin/claude.exe`，与 Codex 走的"直接部署"模式对齐。

### 修复

- **`installer::run_self_install` 失败兜底**（`crates/installer-core/src/tools/claude_code.rs::install_native`）：原来 `run_self_install(&dest, install_target).await?` 直接传播错误；现在改成 `match`——成功走原路径不变，失败时调用新的 `installer::deploy_binary_to_launcher` 把 staging 里的 bootstrap 复制到 launcher_dir，warn 日志说明走了兜底
- **`crates/installer-core/src/installer.rs` 新增 `deploy_binary_to_launcher`**：跨平台的"复制 + 设权限"helper，复用既有 `make_executable`。等价于 `codex.rs::install_native` 第 89-97 行那段直接部署逻辑

### 改动

- **`installer::run_self_install` 文档注释更正**：原注释声称 `--force` "bypasses the bootstrap's own version check against downloads.claude.ai"，已与 claude.exe 当前行为不符——更正为说明 `--force` 已不再 bypass、错误信息里的"加 --force"建议是过时残留、调用方必须自己接 fallback

### 内部

- fallback 路径上 `auto_apply_install_fixes`（cc-005-onboarding-done）继续生效——它是纯应用层 JSON 写入，不依赖 self-install 的任何中间状态
- PATH 管理由 `env_manager` 模块独立完成（`add_to_path` Tauri 命令 + UI 主动调用），与 self-install 是否跑通无关
- `install_diagnostics::diagnose` 检测 native 安装时只看 `~/.local/bin/claude.exe` 是否存在，fallback 路径下 UI"未检测到本机安装来源"提示会自动消失，识别为 Native 来源——无需改诊断代码
- Codex 安装路径未触碰；它本身就走"下载→解压→直接复制到 launcher_dir"，从来没用过 self-install，这次回归对它没有影响

## [0.4.1] - 2026-05-24

### 安装链路彻底去卡顿 + 用户可手选镜像 + Claude Code 装完免登录卡

v0.4.0 把版本探测改成并发竞速后，用户报告点「安装」按钮仍然能卡 60–120s，最终失败。复盘发现 v0.4.0 漏修了两段 —— `fetch_manifest` 和二进制下载循环仍然是顺序 for + 没有 per-mirror 超时，依赖 reqwest 全局 60s timeout 才能从一个死镜像（典型是国内不可达的 `official: downloads.claude.ai`）切下去；而 sidebar 显示的"4/8 OK"只是 HEAD 探测，跟实际 GET 下载链路弱相关，更加深了误导。这版把这两段也补齐，并把镜像选择权交给用户：高级用户可以强制走 `github-direct`（直连 GitHub）或任一具体镜像；同时 Claude Code 装完会自动应用 `cc-005-onboarding-done`，让用户能直接 `claude login`，不再被官方首次启动的 `api.anthropic.com` 连通性校验拦在登录前。

### 修复

- **`mirrors::fetch_manifest` 顺序循环改并发竞速 + 每镜像 8s 上限**（`crates/installer-core/src/mirrors.rs`）：之前依赖 reqwest 全局 60s timeout 切死镜像，现在跟 `fetch_version` 一样用 `FuturesUnordered`，最坏 8s 切走 `official`，hot mirror ~300ms 就开始拉 manifest
- **二进制下载循环加 per-mirror"拿响应头" 8s 超时**（`crates/installer-core/src/downloader.rs::send_with_timeout`）：新抽象函数包住 `client.get(url).send()` —— 只覆盖连接 + 拿响应头阶段，body stream 不动（避免打断慢网络下的大文件下载）。`download_to_file` 入口走它
- **npm 路径同步收益**：`fetch_npm_manifest` 和 `download_asset`（`crates/installer-core/src/npm_installer.rs`）也换成 `send_with_timeout`，npm 安装路径下死镜像也是 8s 切走而不是 60s

### 新增

- **下载来源下拉**（`src/lib/components/ToolCard.svelte`）：仅 `native` 安装方式下显示。默认「自动（推荐 · 并发竞速）」沿用全列表竞速；可选具体某个镜像（`github-direct` 那一项额外标注「直连 GitHub」）。失败时**不静默 fallback** —— 错误 banner 出现「改用自动模式重试」按钮，让用户明示选择把"用户主动选 mirror"和"自动竞速"两条路径完全分开
- **Claude Code 装完自动应用 cc-005**（`crates/installer-core/src/tools/claude_code.rs::auto_apply_install_fixes`）：往 `~/.claude.json` 写 `hasCompletedOnboarding: true`，让用户在国内 / 中转网络下不被官方首次启动的 anthropic 连通性校验拦在登录前。fix 定义本来就在 `fixes.json` 的 `cc-005-onboarding-done` 里、由「配置修复」面板提供撤销路径
  - 失败不抛错，仅 `tracing::warn!` —— fix apply 是装完的"顺手贴心"，不应阻塞主流程
  - 安装成功消息里追加一行说明，告诉用户"已写入 Claude 配置，可直接 `claude login`；如需撤销请到「配置修复」面板"

### 改动

- **`install_tool` 入口新增 `mirror: Option<String>` 参数**（`crates/installer-core/src/app_state.rs::install_tool` + `src-tauri/src/commands.rs` + `crates/installer-web/src/routes.rs`）：`None` = 自动模式（沿用全列表）；`Some("github-direct")` = 把 `MirrorList` 缩成单元素后传给 `Tool::install`。retain 后为空返 `未知镜像: ...` 错误，避免选错时误走自动
- **`InstallReport` 加 `auto_applied_fixes: Vec<String>`**（`crates/installer-core/src/tools/spec.rs`）：装完顺手 apply 的 fix id 列表透传给前端，便于显式提示用户改动了哪个配置文件
- **`PER_MIRROR_TIMEOUT` 常量集中**（`mirrors.rs`）：8s 上限定义为 pub const，`fetch_version` / `fetch_manifest` / `send_with_timeout` 三处共用，便于以后统一调优
- **删除 `fetch_channel_version` 的外层 10s `tokio::time::timeout` wrapper**（`app_state.rs`）：内层 `fetch_version` 已经有 per-mirror 8s 上限 + 并发竞速，最坏 8s 就返回，外层 wrapper 是给"老顺序循环"兜底的，竞速版本不需要

### 内部

- `mirrors::fetch_version` 与 `fetch_manifest` 失败时 collect 每镜像的失败原因到 `tracing::warn!`（之前丢掉，debug 痛苦）
- `Tool` trait 不动 —— mirror 过滤在 `app_state` 层完成，Tool 实现完全不感知"是否被用户 pin 了某个镜像"
- `ToolCard.svelte` 顶部 `mirror` state（默认 `"auto"`），新增 `handleRetryAuto()`、`mirrorOptionLabel()`；订阅 `mirrorProbes` store 显示每个镜像延迟 / 错误信息
- 前后端 `installTool` API 第 4 参 `mirror?: string | null` 同时改 `tauriApi.ts` + `webApi.ts`（保持 Tauri / Web 两端形状一致的既定约束）

## [0.4.0] - 2026-05-23

### 开发者选项 · 日志查看器 + 镜像版本探测并发竞速

两个独立改动并到一起发：一是把「能不能看到应用自己打的日志」做成开发者选项里的开关，免得遇到启动错误时只能靠用户截屏控制台；二是修了 `fetch_version` 在弱网下被单个慢镜像拖垮 10s 预算的老毛病——这次改完，前端再看到「获取版本失败」基本就是真的所有镜像都挂了，而不是只是头一个卡住。

### 新增

- **开发者选项**（关于页底部）：默认关闭，开启后侧边栏在「配置修复」与「关于」之间出现「查看日志」入口；开关状态写 `localStorage`，刷新保持
- **日志查看器**（`src/lib/components/LogViewer.svelte`）：3 秒自动刷新、滚到底、清除显示、ERROR 红色 / WARN 黄色 高亮
- **后端日志缓冲**（`src-tauri/src/log_buffer.rs`）：自定义 `tracing` Layer 把日志收到内存环形缓冲区，上限 5000 行；新增 Tauri 命令 `get_logs`
- **Web 模式 stub**（`crates/installer-web/src/routes.rs`）：`/api/logs` 返回空数组，保证 web 构建与 API 形状一致

### 改动

- **镜像版本探测：串行 → 并发竞速**（`crates/installer-core/src/mirrors.rs::fetch_version`）：从「按列表顺序一个个试」改为 `FuturesUnordered` 全部并发、第一个返回非空 body 的胜出，每个 attempt 8s 超时兜底。总延迟由最快 mirror 决定，不再被慢 mirror 拖累整个 10s 预算
  - 与既有 `probe_all`（并发 HEAD）的模型对齐——侧栏显示 7/8 在线，按钮就该有 7/8 的概率拿到版本号
- **关于页 REPO 链接**修正到主仓库 `ai-cli-installer`（之前误指向 v0.0.6 前的归档库 `ai-cli-installer-dist`）；按钮文案随之改为「GitHub 仓库」

### 内部

- 前端 `devMode.ts` 新增 store，`Sidebar.svelte` 按 `$devMode` 条件渲染日志入口
- `src/lib/page.ts` 新增 `logs` 页面类型，`App.svelte` 路由
- `src/lib/api.ts` + `services/tauriApi.ts` + `services/webApi.ts` 新增 `getLogs` API（保持 Tauri / Web 两端形状一致的既定约束）
- `fetch_version` 引入 `futures_util::stream::StreamExt` 与 `tokio::time::timeout`，逻辑上的「按序回退」语义被「并发竞速 + 全失败 → AllMirrorsFailed」替代

### 贡献者

- [@LS-plan](https://github.com/LS-plan) (ShuyuS) — feature PR [#3](https://github.com/zuoliangyu/ai-cli-installer/pull/3)：开发者选项 + 日志查看器（前后端 + Web stub）
- [@zuoliangyu](https://github.com/zuoliangyu) — 镜像版本并发竞速、关于页 REPO 链接修正、合并 PR #3

## [0.3.0] - 2026-05-23

### 版本同步失败时的兜底：本地缓存 + 显式失败状态

之前镜像全挂或网络抖动时，前端按钮文案会从「更新到 latest v1.2.3」悄悄降级到「更新到 latest」——视觉差极小但语义完全不同（前者知道目标版本，后者不知道）。结果就是网络好的用户和网络差的用户看到几乎一样的界面，但点下去的实际行为天差地别。这版把两端都打通：后端落盘缓存上次成功的版本号、超时拉长；前端把「拿到」「来自缓存」「完全失败」三态在视觉上区分开。

### 新增

- **版本号本地缓存**（`crates/installer-core/src/version_cache.rs`）：每次 `fetch_channel_version` 成功就把 `(tool_id, channel) → version` 写入 `~/.ai-cli-installer/version-cache.json`；下次拉不到时回退到这个缓存值，并把 `stale=true` 透传到前端
  - 原子写（`.tmp` + `rename`），失败吞掉走 `tracing::warn` —— 这是兜底缓存，不能反过来阻塞主流程
  - `LazyLock<std::sync::Mutex<()>>` 串行化 read-modify-write，规避 `list_tools` 中四个 `tokio::join!` 并发写产生的丢更新
- **`ToolDescriptor` 新增 `latest_version_stale` / `stable_version_stale` 两个 bool 字段**：前后端同时改，前端按这两个字段渲染「· 缓存」后缀和 tooltip 提示
- **「获取版本失败 · 点此重试」按钮**：当连缓存都没有（`latest_version == null`）时，按钮换 `bg-destructive` 配色 + disabled 阻止误装 + onclick 调 `refreshTools()` 重新拉。复用 `busy` 状态锁让其他按钮跟着禁用
- **stale 缓存按钮**：从缓存命中时按钮文案追加 `· 缓存`，加 `title` 提示「未能访问镜像，使用缓存版本号（可能已过期）」——仍然允许点击安装

### 改动

- **镜像超时 5s → 10s**（`app_state.rs::fetch_channel_version`）：弱网环境下让镜像链有更多时间走完串行尝试
- **`<binary> install` 加 `--force` 标志**：跳过 bootstrap 自己回连 `downloads.claude.ai` 的版本校验——我们刚从镜像下载的二进制本身就是对的版本，这一步是冗余的；在国内屏蔽官方端点的网络上，原来这一步会让整个 install 失败
- **`fetch_channel_version` 返回类型** `Option<String>` → `(Option<String>, bool)`：第二个字段标记 stale，跟既有的 `resolve_stable` 返回元组保持一致
- **`resolve_stable` 签名扩展为 `(version, falls_back, stale)`**：stable 通道无独立指针、回退到 latest 时，stale 标记一起跟着 latest
- **`install_channel` 接受 stale stable 作为可安装状态**：UI 上显示「stable · 缓存」的按钮点下去就真的走 stable 路径，不会偷偷换成 latest——真二进制拉取自带重试链，让它去报 `AllMirrorsFailed` 比这里悄悄改通道更诚实

### 内部

- `installer-core` 新增 `version_cache` 模块，3 个单元测试覆盖 JSON round-trip / 空对象解析 / 缺失字段拒绝
- `tools/claude_code.rs` 与 `tools/codex.rs` 的 `descriptor()` 初始化两个新 stale 字段为 `false`
- 前端 `ToolCard.svelte` 重写按钮区块为 `{#if channelFailed(channel)}` 三态分支，`channelLabel` 内部读 `tool.*_version_stale`（与既有 `tool.stable_falls_back_to_latest` 同款闭包读法）
- 新增 `handleRetry()` 异步函数，复用 `busy` 锁与 `refreshTools()`，不引入新 state 变量
- 新增 `build.ps1` / `dev.ps1`：PowerShell 7 的 build / dev 包装脚本，方便本机一键产 bundle 或开 tauri dev

## [0.2.4] - 2026-05-10

### 「故障排查 / 配置补丁」扩充到 33 条 + 标签筛选 + 远程缓存

修复列表从 5 条扩到 33 条，覆盖 CC-006 / CC-005 / CC-017 / CC-WIN / CC-SHELL / CC-SAFE / CC-NET / CC-MCP / CC-TUI / CC-PRIVACY / CC-COMMON 各类。每条仍是对 `~/.claude/settings.json` 或 `~/.claude.json` 的 dotted-path 合并写入，保留所有其它字段。

### 新增

- **远程优先 + 编译时兜底**：app 启动时按 `raw.githubusercontent.com → gh-proxy / fastgit / github.chenc.dev` 顺序拉 `fixes.json`（每条 5s 超时），远程 `updated_at ≥ embedded` 才采用。新加修复改 JSON 推 main 即可对联网用户生效，不需要发版
- **进程内缓存**（`LazyLock<Mutex<Option<Vec<Fix>>>>`）：跨 tab 切换不再重复网络请求；缓存命中时仍重新读盘标注配置状态
- **多标签筛选面板**：每条 fix 在 JSON 里带 `tags` 字段（前端无硬编码分类），用户可勾选多个标签做 OR 组合，叠加三档状态过滤（全部 / 已配置 / 未配置）
- **分页**：每页 10 条，标签或状态变化时回到第 1 页

### 改动

- `FixesSection.svelte` 中 `filteredFixes` / `pageCount` / `pagedFixes` / `configuredCount` 由命令式函数改为 `$derived` 响应式派生值
- 「推荐标签」呼吸动画移除
- `App.svelte` 让 `FixesSection` 常驻挂载（`display: contents/hidden` 切换可见性），保证缓存跨页切换有效

### 修复（v0.2.4 内补丁）

- 分页按钮一点就崩：`setPage` 里把 `pageCount` 当函数调用了（`pageCount()`），但同次重构已经把它改成 `$derived` 值，应去掉括号
- `tagOptions` 在模板里被以函数调用、每次响应式更新都重算 Map，改成 `$derived.by(...)` 与同文件其他派生值保持一致

### 内部

- 新增 `crates/installer-core/src/fixes.rs` 中 `cached_fixes` / `cache_fixes` / `remote_is_fresh_enough` 等辅助
- 新增 4 个单元测试：远程更新逻辑、缓存读写

### 贡献者

- [@LS-plan](https://github.com/LS-plan) (ShuyuS) — feature PR [#2](https://github.com/zuoliangyu/ai-cli-installer/pull/2)：33 条修复扩充、远程缓存、标签筛选面板、分页、`$derived` 重构
- [@zuoliangyu](https://github.com/zuoliangyu) — 代码审查 + 合并后修正（`pageCount()` 调用、`tagOptions` 改为 `$derived`）

## [0.2.3] - 2026-05-08

### 新增：手动检查更新 + 启动自动检查

后端的 `tauri-plugin-updater` 早就配好了 endpoint 和 pubkey，但前端从来没接进去。这版接上，参考同系列 [AI Session Viewer](https://github.com/zuoliangyu/AI-Session-Viewer) 的设计：

- **启动 1.5 秒后静默检查**一次（避开 `list_tools` 的网络抢资源），发现新版本弹系统对话框「立即更新 / 暂不更新」，点更新就走 `downloadAndInstall` → `relaunch`
- **关于页 → 项目卡片**新增 `UpdateIndicator` 区块：当前版本号、手动「检查更新」按钮、release notes 预览、下载进度条、安装中、失败重试等所有状态
- **Sidebar 底部版本号**改为可点击按钮，跳到关于页；有新版本时旁边显示青色 ping 小点
- **右下角浮窗 `UpdateToast`**：发现新版且未 dismiss 时悬浮显示「v X → v Y / 更新并重启 / 忽略」
- 「忽略此版本」会写 `localStorage`（`aci_update_dismissed_version`），同版本不再二次打扰；下次有更高版本再次提示

### 内部

- 新增 `src/lib/updateStore.ts`：Svelte writable + `loadCurrentVersion` / `checkForUpdate` / `downloadAndInstall` / `openDownloadPage` / `dismiss` / `runStartupCheck` 一组 action
- 新增 `src/lib/components/UpdateIndicator.svelte`、`UpdateToast.svelte`
- 复用已有的 `@tauri-apps/plugin-updater` + `@tauri-apps/plugin-process` + `@tauri-apps/plugin-dialog`（package.json 之前就装了）

## [0.2.2] - 2026-05-08

### 修复

- **启动时不再闪 cmd 黑窗群**：Windows 下 `list_tools` 在初始化时会并发 spawn 数个 `cmd /c npm` / `cmd /c pnpm` / `where` 等 console 子进程，每个都会闪一个黑窗。给所有 spawn 加上 `CREATE_NO_WINDOW (0x08000000)` 创建标志，子进程依然能正常 IPC，但不再出现窗口。

### 内部

- `crate::proc` 新增 `silence_windows` / `silence_windows_std` 两个公共 helper，对外暴露给 `tokio::process::Command` 和 `std::process::Command` 两种调用方
- 静默覆盖：诊断/检测路径（`shell_command` / `run_executable` / `resolve_command_path`）、`env_manager::windows` 的 PowerShell（系统 PATH 用 UAC outer + 用户 PATH 用 local）、`installer::run_self_install` 的 `claude install`、`app_state::open_path_with_system` 的 `cmd /c start`

## [0.2.1] - 2026-05-08

### 安装诊断更鲁棒，覆盖 pnpm / yarn / bun / nvm

`detect_installed` 之前在 Windows 走 `Command::new("codex")` 直接 spawn，碰到 `.cmd` shim、桌面进程 PATH 不全、nvm-windows 这些场景会失败 → 顶部显示"未安装"，但实际机器上是有的。这版把整条命令调用链统一收口到 `crate::proc`，并扩展了诊断来源。

### 新增

- **pnpm / yarn / bun / nvm 检测**：诊断列表里独立标识各家全局安装，分别带颜色徽章（pnpm 琥珀 / yarn 蓝 / bun 粉 / nvm 翠绿）
  - pnpm 走 `pnpm bin -g`，yarn 走 `yarn global bin`，bun 读 `BUN_INSTALL` 环境变量或 `~/.bun/bin`
  - nvm 扫 `~/.nvm/versions/node/*/bin/<cmd>`（Mac/Linux）和 `%APPDATA%\nvm\v*\<cmd>(.cmd|.exe|.ps1)`（Windows nvm-windows）
- **PATH 状态徽章**：每条 install 行新增三态——绿色「当前 PATH」/ 黄色「被遮蔽」/ 红色「未在 PATH」
- **PATH 提示区块**：当所有安装都不在 PATH，红色提示提醒命令在终端会找不到；当有部分被遮蔽，黄色列出被同名命令拦截的来源
- **`crate::proc` 模块**：`shell_command` / `run_executable` / `resolve_command_path`，统一在 Windows 下走 `cmd /c` 来跑 `.cmd`/`.bat` shim；解决 `Command::new("npm")` 在 Tauri 桌面进程下不可靠的问题

### 改动

- `tools/codex.rs`、`tools/claude_code.rs` 的 `detect_installed`：从直接 spawn `codex` / `claude` 改为先 `where`/`command -v` 解析路径再 `cmd /c <path> --version`
- `npm_installer.rs` 全部 `Command::new("npm"|"node")` 收口到 `shell_command`（影响 `npm prefix -g` / `npm list -g` / `npm cache add` / `npm install -g`）
- `detect_npm_global` 加 fallback：`npm list -g` 失败也会扫已知 npm 全局 bin 目录（`%APPDATA%\npm`、`%APPDATA%\nvm\nodejs`、`~/.npm-global/bin`、`/usr/local/bin`、`/opt/homebrew/bin`），找到 shim 就跑 `--version` 拿版本号
- `Tool::detect_installed` 返空时，`list_tools` 从 `installations` 反推 `installed_version`（按 current_path → 任一带版本的优先级），避免顶部「未安装」与诊断「找到 v0.x.x」不一致
- `where`/`command -v` 解析失败但仅有一条 install 在 PATH 中时，自动认定其为 PATH winner（标 `current_path=true`），避免错标"被遮蔽"
- `ToolInstallation` 新增 `on_path: bool` 字段（与 `current_path` 区分：在 PATH 但未 winning）
- 隐藏 launcher_dir PATH 行（一键加入系统 PATH 按钮）当用户没有 native 安装时——npm/pnpm/yarn/bun 用户不需要这步

### 修复

- Windows 上 npm 装的 codex/claude 顶部一直显示"未安装"
- `where` 解析失败时全部 install 都被错标"被遮蔽"

## [0.2.0] - 2026-05-08

### UI 重构：与 AI Session Viewer 对齐设计语言

参考 [AI-Session-Viewer](https://github.com/zuoliangyu/AI-Session-Viewer) 的视觉，把单页布局改成 **Sidebar + 多页 + Cerulean Flow 主题**，作为同系列工具保持视觉一致。功能与 v0.1.0 等价。

### 新增

- **Tailwind CSS + Cerulean Flow 主题**：HSL 变量驱动的青绿主色调，明暗双套配色
- **三档主题切换**（亮色 / 跟随系统 / 暗色）：Sidebar 底部 ☀ ▣ ☾ 三按钮，写入 `localStorage`，自动响应系统主题变化
- **左侧 Sidebar 导航**：CLI 工具 / 中转预设 / 配置修复 / 关于，本地 page store 切换主区域
- **Sidebar 镜像状态卡**：常驻显示镜像可用数量与每条镜像延迟，点击重新探测
- **「关于」整页**：作者 / 邮箱 / QQ 群 / 哔哩哔哩 / GitHub，并加「同系列工具 → AI Session Viewer」链接
- 引入 `lucide-svelte` 图标库

### 改动

- `App.svelte` 拆为 `Sidebar` + 内容区两栏布局，主内容区域居中固定宽度
- `app.css` 由 `--bg/--accent` 等浅色橙主题改为 Cerulean Flow 的 HSL token 体系，配合 Tailwind `@apply`
- 所有组件（`ToolCard` / `PresetSection` / `FixesSection` / `About` / `ProgressBar`）改为 Tailwind class，按 Session Viewer 的卡片 / 徽章 / 模态框形态重写
- 「关于」由 modal 改为整页；旧的「v 版本号 · 关于」footer 入口移到 Sidebar 导航
- `MirrorStatus.svelte` 删除，能力合并进 Sidebar
- 新增 `src/lib/theme.ts` 与 `src/lib/page.ts` 两个 store

### 内部

- `tailwind.config.js` 把 HSL CSS 变量映射成 `bg-primary` / `text-muted-foreground` / `border-border` 等 Tailwind 颜色 token，方便后续与 Session Viewer 共享 class 体系
- `lucide-svelte` v1 已删除 `Github` 等品牌图标，About 内 GitHub 入口改用内联 SVG path

## [0.1.0] - 2026-05-08

### 重大变更：架构解耦

参考 [AI-Session-Viewer](https://github.com/zuoliangyu/AI-Session-Viewer) 的分层结构，把单 crate 改成 **Cargo workspace + 双前端 API 层**。运行行为对终端用户保持一致；面向开发者是一次结构性重构。

### 新增

- **Cargo workspace**（3 个 crate）：
  - `crates/installer-core` — 纯逻辑核心库，零 Tauri 依赖。包含 mirrors / downloader / verifier / installer / npm_installer / platform / upstream / fixes / presets / install_diagnostics / env_manager / tools。`fixes.json` 也跟着挪进核心
  - `src-tauri` — 仅留 Tauri 入口 + 薄壳 commands，每个 command 转发到 `installer_core::app_state::*`
  - `crates/installer-web` — Axum HTTP + WebSocket 服务，`rust-embed` 嵌入 `dist/`，与桌面端共享同一份核心逻辑
- **Web 模式**：可作为本地 / 远程服务器运行，浏览器访问。`/api/*` 路由覆盖 14 个原 Tauri command；`/ws/progress` 用 `tokio::broadcast` 推送下载进度，与桌面端的 `download-progress` 事件等价
  - 启动：`npm run build:web && cargo run -p installer-web`
  - 配置：`INSTALLER_HOST` / `INSTALLER_PORT`（默认 `127.0.0.1:3210`）
- **前端双 API 层**（`src/lib/`）：
  - `services/tauriApi.ts` — `invoke` + `listen`
  - `services/webApi.ts` — `fetch` + `WebSocket`，函数签名 1:1 对齐 tauriApi
  - `api.ts` — 编译时按 `__IS_TAURI__` 派发；保留所有命名导出，组件 `from "../api"` 不变
- Vite 加 `__IS_TAURI__` / `__APP_VERSION__` define，footer 版本号改用编译时变量

### 改动

- **进度回调抽象**：`AppHandle::emit("download-progress", ...)` 替换为 `ProgressCallback = Arc<dyn Fn(DownloadProgress) + Send + Sync>`。Tauri 侧 wrap 成 emit；Web 侧 wrap 成 broadcast
- **`fixes.json` 远程 URL** 改指向新位置 `crates/installer-core/fixes.json`（旧客户端落到 embedded fallback，无功能影响）
- **构建产物路径**：从 `src-tauri/target/release/bundle/` 改为 workspace 根 `target/release/bundle/`（cargo workspace 默认行为）
- **CI workflow**：rust-cache `workspaces` 字段从 `src-tauri` 改为 `.`；删除遗留的 `src-tauri/Cargo.lock`，根 `Cargo.lock` 纳入版本控制

### 内部

- 新增 `installer_core::progress::{DownloadProgress, ProgressCallback, noop_progress}`
- 新增 `installer_core::app_state` 服务层 — `list_tools / install_tool / list_fixes / apply_fixes / check_path_status / list_claude_presets / open_path` 等 14 个统一入口，桌面端和 Web 端共用
- `Tool::install` 签名 `app: AppHandle` → `progress: ProgressCallback`
- `PathScope` 加 `Deserialize`，HTTP `POST /api/path/{add,remove}` 可直接收 `{"scope":"user"|"system"}` JSON
- 前端 vite 构建产物按模式自动二选一：Tauri 模式只打 tauriApi，Web 模式只打 webApi（动态 import + tree-shaking）

### 迁移注意

- 重构后 v0.0.12 已装的桌面用户可正常通过 updater 升级到 v0.1.0；行为没有用户可见变化
- 开发者拉取更新后，第一次 `cargo build` 会重新填充 root `target/`；旧的 `src-tauri/target/` 可手动删除
- `tauri.conf.json` 的 `frontendDist: "../dist"` 仍指仓库根 `dist/`，不变

## [0.0.12] - 2026-05-08

### 新增

- **安装诊断**：工具卡片新增「安装诊断」区块，分别识别 Native / npm 全局 / PATH 三个来源的安装，标注当前 PATH 上生效的来源、是否归本应用管理，并在检测到多重安装时给出处理建议
- **修复项配置状态**：「故障排查 / 配置补丁」区块按 `配置文件当前值 == 期望值` 判定每条 fix 是否已配置，支持 全部 / 已配置 / 未配置 三档过滤；已配置项可一键「取消配置」（仅当前值与期望值完全匹配时才会删除，避免误删用户自定义）
- **触达文件可点击**：应用 / 取消修复后的提示信息会列出受影响的 JSON 文件路径，点击用系统默认应用打开
- **启动窗口尺寸**：首次启动时自动按当前显示器 60% 尺寸居中（仅首次，后续启动尊重用户调整后的窗口位置）

### 修复 (v0.0.12 内补丁)

- `path_starts_with` 在 Windows 上改走组件级大小写无关比较，避免 `managed` 标记被路径大小写差异误判
- stable 通道镜像无独立指针时显式标记 `stable_falls_back_to_latest`，UI 显示「stable (跟随 latest v…)」防止版本号误读为 stable 自身的版本
- `open_path` 命令收紧：仅允许 `.json` 文件、需通过 `canonicalize`，Windows 改用 `cmd /c start ""` 用默认关联应用打开而不是不可靠的 `explorer.exe <file>`

### 内部

- 新增 `install_diagnostics` 模块：并发探测 native 路径 + `npm list -g --json` + `where`/`command -v` 三个来源，归一为 `ToolInstallation { source, version, path, current_path, managed }`
- `fixes.rs` 加 `annotate_config_status` / `remove_dotted` / `get_dotted` + `remove_selected` 命令，配套 `RemoveReport` 类型；新增 4 个单元测试覆盖 dotted-path get/set/remove
- `ToolDescriptor` 加 `latest_version` / `stable_version` / `stable_falls_back_to_latest` / `installations` 字段，`list_tools` 用 `tokio::join!` 并发执行 8 个探测任务（每个工具 4 项：installed / latest / stable / 诊断）
- `install_diagnostics::path_starts_with` 加 Windows / Unix 平台条件单元测试

### 贡献者

- [@LS-plan](https://github.com/LS-plan) (ShuyuS) — feature PR [#1](https://github.com/zuoliangyu/ai-cli-installer/pull/1)：安装诊断、修复项配置状态、窗口居中
- [@zuoliangyu](https://github.com/zuoliangyu) — 代码审查 + 后续修正（commit `c5bd0bc`）

## [0.0.11] - 2026-05-07

### 改动

- **npm 安装走自家镜像 (.tgz)**：选「npm」安装方式时，app 不再去 `registry.npmmirror.com` 拉，而是从我们的 mirror release 下载 `.tgz` 用 `npm install --offline` 装
  - 全程走 GH 加速代理链（gh-proxy / fastgit / yylx / chenc / ghproxy.net / ghfast / 直连），与 native 路径同一套机制
  - 每用户只下 2 个 .tgz：主包 (~13KB) + 当前平台子包 (~80MB)，总量跟 native 路径相当
  - SHA256 校验对照 mirror 同步时记录的 `npm-manifest.json`
  - **失败回退**：mirror 拉失败 / 校验失败 / npm 装失败 → 自动 fallback 到 `npm install -g <pkg> --registry npmmirror`（原 v0.0.8 行为）

### 内部

- `Mirror::asset_url(version, asset)` — 通用资产 URL 构造，取代之前只能 `{platform}-{binary}` 模板的限制
- `npm_installer` 加 `install_via_mirror_tarballs(client, mirrors, version, platform)`：抓 `npm-manifest.json` → 下两个 tgz → `npm cache add` 平台包 → `npm install -g <main> --include=optional --prefer-offline`
- 同时支持 Claude Code 的「分包式」打包（每平台独立 npm package）和 Codex 的「版本别名式」打包（单包多版本变种）—— 通过 `NpmManifestEntry::detect_platform()` 智能区分
- 暂存目录 `~/.cache/ai-cli-installer/npm/<version>/` 装完即清

### 镜像仓库改造（v0.0.11 配套）

- `claude-code-mirror` / `codex-mirror` sync workflow 都加 `sync-npm.sh`，每次同步顺手把 npm tarballs 也镜像
- 已同步：claude-code-mirror v2.1.132（18 资产）+ codex-mirror v0.128.0（16 资产）
- 同时移除两个 mirror 仓库的 `cleanup-old-releases` 任务——纯镜像仓应保留所有历史

## [0.0.10] - 2026-05-07

### 改动

- **修复列表改为远程拉取**：app 启动时从 GitHub 直接拉最新 `fixes.json`，编辑 fix 不再需要发新版
  - 候选 URL：raw.githubusercontent.com 直链 → gh-proxy / fastgit / github.chenc.dev 三个加速代理串行尝试
  - 5 秒超时，全部失败时 fallback 到编译时嵌入的版本（保证离线 / 远程全挂时 UI 仍可用）
  - 维护方式：直接编辑 [`src-tauri/fixes.json`](src-tauri/fixes.json) 推到 main，下一次用户启动应用就生效

### 内部

- `fixes::list_fixes` 改为 async + `&reqwest::Client` 参数（复用 AppState 的全局 client）
- `fixes::apply_selected` 同样改 async，应用前先尝试拿远程最新定义，离线时退到嵌入版
- 新增 `fetch_remote` / `parse_embedded` / `list_fixes_embedded` 辅助函数

## [0.0.9] - 2026-05-07

### 新增

- **故障排查 / 配置补丁**：主界面新增「故障排查 / 配置补丁」区块
  - 内置 5 条来自 [OCC 配置文档](https://docs.openclaudecode.cn) 的常见修复
    - **CC-006**：禁用实验性 Beta 参数（解决 AWS 分组 400 invalid beta flag）
    - **CC-017**：跳过 WebFetch 预检（国内网络下让 WebFetch 可用，强烈推荐）
    - **CC-005**：标记 Onboarding 已完成（绕过首次启动连通性校验）
    - 关闭遥测 / 错误上报（隐私）
    - 不附加 `Co-Authored-By` 提交标记
  - 用法：勾选后点「应用」，对应字段自动写入 `~/.claude/settings.json` 或 `~/.claude.json`
  - **保留**配置文件已有的所有其他字段，只改/加选中的键
  - 每条修复显示要写入的目标文件、JSON 路径、值，所见即所得
  - 支持点开 OCC 完整文档详细了解

### 内部

- 新增 `src-tauri/fixes.json`：JSON 数据源，结构化 fix 列表，编译时通过 `include_str!` 嵌入二进制（不依赖网络）
- 新增 `fixes.rs` 模块：`Fix` / `Patch` / `TargetFile` 类型 + dotted-path setter（支持 `env.X.Y` 这样的嵌套路径）+ 文件级合并写入（按 target 分组减少 I/O）
- 新增 2 个 Tauri 命令：`list_fixes` / `apply_fixes`
- 后续加新修复只需编辑 `fixes.json` 即可，新版本发出去就生效

## [0.0.8] - 2026-05-07

### 新增

- **npm 安装路径**：Claude Code 和 Codex 现在都能选择 npm 路径安装
  - Claude Code → `npm install -g @anthropic-ai/claude-code`（需 Node ≥ 18）
  - Codex → `npm install -g @openai/codex`（需 Node ≥ 16）
  - 默认走淘宝 npm 镜像 `https://registry.npmmirror.com`，国内速度起飞
  - **不**永久修改用户的 npm config（registry 通过 `--registry` 参数一次性传入）
  - 工具卡片新增「安装方式」单选条：镜像加速 (推荐) / npm
- **「检测已安装版本」加 PATH 回退**：之前只查 `~/.local/bin/`，现在如果该路径无文件会降级到 PATH 查找，npm 装的版本（在 `npm prefix -g`）也能被识别
- 后端新 `detect_node` Tauri 命令（前端可独立查询 Node 状态）

### 内部

- `tools/spec.rs` 加 `InstallMethod` 枚举（Native / Npm）+ `npm_package` / `npm_min_node` trait 方法
- `InstallReport` 加 `method` 字段，前端能区分本次装的是哪条路径
- `npm_installer.rs` 新模块（120 行）：Node 版本检测 + `npm install -g --registry ...` + `npm prefix -g` 解析全局 bin 目录
- `ToolDescriptor` 加 `supports_npm` / `npm_package` / `npm_min_node` 字段，UI 自动显示对应控件

### 跳过

- v0.0.7 计划过的 Gemini CLI 集成不做了——Gemini 只有 npm 路径，跟现在「专注 Claude Code + Codex」的目标重叠度低

## [0.0.7] - 2026-05-07

### 新增

- **Codex CLI 支持**：新增 OpenAI Codex CLI 工具卡，与 Claude Code 同样的镜像加速安装体验
  - 镜像源：[zuoliangyu/codex-mirror](https://github.com/zuoliangyu/codex-mirror)（每日定时同步 openai/codex 的 GitHub Releases）
  - 6 平台支持（darwin/linux/win32 × x64/arm64）
  - .zst 压缩格式（每平台 ~60 MB，比 .tar.gz 小 30%），下载后客户端 zstd 解压到 `~/.local/bin/codex(.exe)`
  - 共享 7 个 GitHub 加速代理（gh-proxy / fastgit / yylx / chenc / ghproxy.net / ghfast）
- `Tool` trait 加 `mirror_list(&self) -> MirrorList`，每个工具自带镜像源配置（Claude Code → claude-code-mirror，Codex → codex-mirror）
- `MirrorList::builtin_for(repo, with_upstream)` — 参数化镜像列表构造
- `PlatformEntry` 加 `runtime_binary` 字段，支持「下载文件名 ≠ 运行时文件名」（Codex 下载 `codex.zst`，解压后 `codex`）

### 改动

- **发版策略转单仓库**：本仓库 v0.0.7+ 由私有改为公开，源码与发版产物都在本仓库 Releases 下，不再走 `ai-cli-installer-dist` 跨仓库链路
  - `release.yml` 简化：去掉 `DIST_REPO_PAT` secret 依赖，全用内置 `GITHUB_TOKEN`
  - Tauri updater endpoint 改为 `https://github.com/zuoliangyu/ai-cli-installer/releases/latest/download/latest.json`
  - `ai-cli-installer-dist` 仓库保留作为 v0.0.1~v0.0.6 历史归档，不再维护
- v0.0.6 已装用户的 updater 端点指向旧仓库，**收不到 v0.0.7+ 自动更新**，需要手动从本仓库 Releases 重新下载一次

### 内部

- 新增 `tools/codex.rs` 模块，180 行实现完整安装流程
- 新增依赖 `zstd = "0.13"`（用于 .zst 解压）
- `commands.rs` 改造：每个工具调用自己的 `mirror_list()`，`AppState.mirrors` 字段保留作为 UI 镜像状态展示用（默认 Claude Code 的镜像列表）

## [0.0.6] - 2026-05-07

### 新增

- **「关于」弹窗**：footer 点击「v0.0.6 · 关于」按钮打开
  - 作者：左岚（链接到[哔哩哔哩主页](https://space.bilibili.com/27619688)）
  - 项目：[GitHub Releases](https://github.com/zuoliangyu/ai-cli-installer-dist)
  - 应用版本号
  - ESC / 点击外部 / 点击「关闭」按钮关闭
- 引入 `@tauri-apps/plugin-shell`，链接通过 `shell.open()` 走系统默认浏览器打开（不会卡在 WebView 内）
- **中转站快捷配置**：主界面新增「中转站快捷配置」区块
  - 内置预设：
    - **Micu (米醋)** — `https://www.micuapi.ai`（v0.0.6 起的新地址，不再用 cc-switch-web 老仓库的 `openclaudecode.cn`）
    - **E-FlowCode** — `https://e-flowcode.cc`
  - **同步 cc-switch**：自动读 `~/.cc-switch/cc-switch.db` 的 claude providers 表（只读、最佳努力，db 不存在或解析失败静默跳过），与内置预设合并去重（按 base_url 大小写无关）
  - 应用预设：仅写入 `~/.claude/settings.json` 的 `env.ANTHROPIC_BASE_URL` + `env.ANTHROPIC_AUTH_TOKEN`，**保留**已有的 `effortLevel` / `enabledPlugins` / 其他 `env.*` 字段
  - 主界面显示当前激活的 BASE_URL，匹配的预设卡片标「使用中」徽章
  - v0.0.6 仅支持 Claude（Codex / Gemini 在路上）

### 内部

- 新增 `presets.rs`：Claude 预设抽象 + cc-switch DB 读取 + settings.json 合并写入
- 新增 3 个 Tauri 命令：`list_claude_presets` / `get_claude_settings` / `apply_claude_preset`
- 引入 `rusqlite` 依赖（bundled SQLite，跨平台）

### 注意

`~/.claude/settings.json` 是用户级配置，与 cc-switch 共享。如果你正在用 cc-switch 切换 provider，本应用的「应用预设」会覆盖 cc-switch 写入的 `BASE_URL` / `AUTH_TOKEN`。两者互相可见，无需手动同步——但同时只能有一个生效。

## [0.0.5] - 2026-05-07

### 修复

- **Windows updater 字段对齐 Tauri v2 协议**：v0.0.3/v0.0.4 错误地以为 Windows 需要 `.nsis.zip` 包装，实际上 Tauri 2 的 v2 updater 在 Windows 直接下载 NSIS `.exe` 安装器并用 `.exe.sig` 验签
- 删除「Upload Windows updater bundles」步骤（瞎折腾——Tauri 根本不生成那些 `.zip`，"Looking for artifacts in:" 列出的是预期路径而非实际文件）
- `latest.json` 的 `windows-x86_64` 现在指向 `*_x64-setup.exe` + `.exe.sig`，匹配 Tauri 实际产物

## [0.0.4] - 2026-05-07

### 修复

- v0.0.3 的「Upload Windows updater bundles」步骤用 `shopt -s nullglob` + bash glob，在 Windows git-bash runner 上未匹配到 `.nsis.zip` / `.msi.zip` 文件，导致这些文件没上传、`latest.json` 里 Windows signature 为空、Windows 用户实际上无法自动更新
- 改用 `find` 显式查找，匹配失败时打印 bundle 目录内容并 exit 1（之前是静默通过）

### 影响

- Windows 用户从 v0.0.1/v0.0.2/v0.0.3 任一版本启动 app，updater 应该能正确识别 v0.0.4 并提示更新（v0.0.3 latest.json 的 Windows 字段虽然空，但 GH `releases/latest/download/latest.json` 已被 v0.0.4 覆盖）

## [0.0.3] - 2026-05-07

### 修复

- **Tauri updater 链路打通**：v0.0.1/v0.0.2 都缺 `latest.json`（updater 必需的元数据文件），导致已装用户永远收不到更新提示。本版起每次发版自动生成并上传 `latest.json`
- **Windows updater 包补齐**：`tauri-action` 在 `tagName: ''` 模式下会过滤掉 `.nsis.zip` / `.msi.zip`（Windows updater 实际使用的产物），现在显式额外上传

### 内部

- `release.yml` 新增 `generate-latest` 作业：所有 build 完后下载各平台 `.sig`，用 jq 拼出 `latest.json`，跨仓库上传到 dist release
- `publish` 作业现在依赖 `generate-latest`，确保 latest.json 在 release 公开前到位
- 三平台 url 模式：
  - `windows-x86_64` → `..._x64-setup.nsis.zip`
  - `darwin-aarch64` → `....app.tar.gz`
  - `linux-x86_64`   → `..._amd64.AppImage`

## [0.0.2] - 2026-05-07

### 新增

- **PATH 管理**：工具卡片新增 PATH 状态行，区分「系统 PATH ✓ / 仅用户 PATH / 仅当前会话 / 未在 PATH」四档
  - 一键加入系统 PATH（Windows 弹一次 UAC，提权 PowerShell 写 `HKLM\System\...\Environment\Path` + 广播 `WM_SETTINGCHANGE`）
  - 一键移除（同样需要 UAC）
  - 用户取消 UAC（exit code 1223）会展示明确错误提示
- 三平台共用 `~/.local/bin` 作为 launcher 目录（Claude Code 在 Windows 上也是 Unix 风格布局）
- 新 Tauri 命令：`check_path_status` / `add_to_path` / `remove_from_path`
- Tool trait 加 `launcher_dir(&self)`，为后续多工具准备

### 修复

- **Windows 已安装版本检测**：v0.0.1 错误地查 `%LOCALAPPDATA%\Programs\claude\claude.exe`，实际路径是 `~\.local\bin\claude.exe`，导致 Claude Code 装着也显示「未安装」（不影响新装/更新）
- `release.yml` 的 prepare 步骤加 `--target main`，防止 dist 仓库在「无 main 分支」状态下 publish 失败（HTTP 422 "Repository is empty"）

### 已知限制

- macOS / Linux 的「系统 PATH」（`/etc/profile.d/`）写入需要 sudo，v0.0.2 在这两个平台 fallback 到用户 rc 文件（`~/.bashrc`/`~/.zshrc`/`~/.profile`）。系统级写入留给 v0.0.3
- Windows 用户首次 UAC 弹窗后，必须开新终端窗口才能看到 PATH 生效（已知 Windows 限制，已在 UI 提示）

## [0.0.1] - 2026-05-07

首次发版。

### 新增

- Tauri v2 + Svelte 5（Runes 模式）+ TypeScript 桌面应用骨架
- Rust 后端模块化结构：
  - `upstream` — 读取官方 / 镜像 manifest
  - `mirrors` — 镜像枚举、并发测速、故障切换
  - `downloader` — reqwest 流式下载 + 进度事件回传给前端
  - `verifier` — SHA256 校验
  - `installer` — 调用 binary 的 `install` 子命令完成自举安装
  - `platform` — OS / arch / Linux musl 检测
  - `tools` — Tool trait 抽象，预留 Codex 等扩展点
- **Claude Code 工具支持**：
  - 自动检测已安装版本（`~/.local/bin/claude --version`）
  - 走镜像加速下载二进制
  - 校验 SHA256 与官方 manifest 一致
  - 调用 binary `install latest` / `install stable` 完成自举
  - 支持 latest / stable 双通道
- **镜像加速**：
  - 上游直连 `downloads.claude.ai`
  - 自建 GitHub Release 镜像（`zuoliangyu/claude-code-mirror`，每日同步）
  - 7 个 GitHub 加速代理候选（gh-proxy / fastgit / yylx / chenc / ghproxy.net / ghfast 等）
  - 启动时并发测速、故障自动切换
  - 镜像列表从 `mirrors.json` 动态拉取，无需更新应用即可调整
- **CI/CD**：
  - tag 推送触发 `release.yml`，三平台并行构建（Windows x64 / macOS arm64 / Linux x64）
  - 跨仓库推送：私有源码 → 公开 `ai-cli-installer-dist` Release
  - Tauri 内置 updater 支持，含签名验签
- **同步基础设施**：
  - 配套 `claude-code-mirror` 仓库每日 cron 同步 8 平台二进制
  - 自动校验 SHA256，失败时开 issue
  - 通道指针 `channels/{latest,stable}.txt` 自动更新

### 已知限制

- 暂时仅支持 Claude Code，Codex 在 v0.0.2+ 加入
- 未提供代码签名（Windows SmartScreen / macOS Gatekeeper 首次运行有警告，需手动允许）
- macOS x64（Intel）平台未在 CI 矩阵中，仅 arm64
- 镜像仓库 GitHub UI 上的 "Latest" 标记可能与实际 latest 不符，应用以 `channels/latest.txt` 为准
