# KuKu Remote `v0.1.9.049` (2026-12-27)

**Fix 80s stale-IPv6 direct-dial hang, unabortable connect cancel lockup, cross-window duplicate reconnect race, and 0-frame stage UX**  
*修复直连书签旧 IPv6 拖慢 80s、取消连接未中止后端直连锁与跨窗口重复重连及 0 帧等待体验*

### 🐛 Bug Fixes
- **`connect`**: Stop appending TCP-failed stale tier2_other IPv6 endpoints when pre-probe already found reachable targets; stop retrying alternate IPs on post-E2EE REMOTE_RPC_TIMED_OUT while preserving highest-progress error priority; enforce total direct-dial wall budget (40s manual / 15s auto-reconnect)
- **`connect`**: Add watch-based abortable pending direct-connect registry and cancel_pending_direct_connect IPC so cancelling, disconnecting, or starting a new manual connect immediately aborts in-flight dials and releases connect_lock_for without 2-4m pileup or ghost disconnects; deduplicate cloud-mesh connects
- **`ui`**: Prevent main window from running duplicate 6s auto-reconnects for hosts owned by an open standalone stage window; cap consecutive 0-frame reconnects at 3 before surfacing exhausted diagnostics; add 3.2s slow-connect timer & route-switch button to DesktopSplitHome connecting card, guard no-op switch button without hostId, and add clear pre-first-frame title, Switch IP, Disconnect & Back buttons, and relay-unavailable toast to the 0-frame stage card

### 📋 中文更新说明
- **[修复 · `connect`]** 修复书签直连在 TCP 预检已命中可达地址后仍盲目追加不可达旧 IPv6 候选、同一已连通主机 Hello→Welcome 超时（REMOTE_RPC_TIMED_OUT）仍重复尝试备用 IP 并用末尾旧 IPv6 超时覆盖真实错误导致单次连接卡满 80.2 秒的问题，并补齐直连总耗时预算（手动 40s / 自动重连 15s）
- **[修复 · `connect`]** 新增可中断的后端直连取消注册表与 cancel_pending_direct_connect 命令：取消连接、断开主机或发起新的手动直连时立即中止在途直连并释放连接锁，根治连接锁 FIFO 排队 2~4 分钟及恢复瞬间幽灵断连；同时补齐云节点直连防重复点击去重
- **[修复 · `ui`]** 修复桌面主窗口与独立远控窗口同时对同一离线主机触发 6 秒自动重连竞态的问题；新增连续 3 次 0 帧重连上限防止无限重置循环，为桌面主窗口连接中浮卡补齐 3.2 秒慢连接计时与换线入口，并为 0 帧等待卡片补充明确首帧等待标题、切换线路与断开返回按钮及中继不可用提示

### 📦 Official Build Artifacts & Verification

- **Windows x64**: `KuKu-Remote-windows-x64-setup.exe`, `KuKu-Remote-windows-x64.msi`, `kuku-windows-x64.exe`, `kuku-remote-core-win-x64-0.1.9.049.exe.gz`
- **macOS Apple Silicon (`arm64`)**: `KuKu-Remote-0.1.9.049-arm64.dmg`, `KuKu-Remote-macos-arm64-0.1.9.049.app.tar.gz`, `kuku-darwin-arm64`, `kuku-remote-agent-darwin-arm64`
- **macOS Intel (`x86_64`)**: `KuKu-Remote-0.1.9.049-x64.dmg`, `KuKu-Remote-macos-x64-0.1.9.049.app.tar.gz`, `kuku-darwin-x64`, `kuku-remote-agent-darwin-x64`
- **Linux (`x86_64` & `aarch64`)**: `.deb`, `.AppImage`, `kuku-remote-core-linux-x64-0.1.9.049.gz`, static `kuku-remote-agent-*`, `kuku-linux-*`
- **Android (`arm64-v8a`, fixed release keystore SHA-256)**: `full`, `controller`, `agent` APKs
- **iOS / iPadOS 14+ (`arm64`)**: `KuKu-Remote-ios-arm64-unsigned.ipa`
- **Split UI OTA (`UIBundle`)**: `ui-bundle-0.1.9.049.tar.gz`
- **Verification**: Every binary and Split OTA archive is accompanied by `.sha256`, `SHA256SUMS.txt`, and GitHub Build Provenance Attestation.
