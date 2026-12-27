# KuKu Remote `v0.1.9.048` (2026-12-27)

**Add core 1-to-N multi-device batch file distribution and per-host concurrent transfer queue & Fix 96-frame long-GOP false PLI demotion storm, Android Fake-IP DNS bypass, macOS virtual display 4K jump, and mobile KuKu-GFX overflow**  
*新增核心 1→N 多设备批量文件分发与跨主机并发传输队列、修复 96 帧长 GOP 假丢包 PLI 降级风暴、Android Fake-IP DNS 绕过、macOS 虚拟屏跳 4K 与移动端 KuKu-GFX 误熔断*

### 🐛 Bug Fixes
- **`p2p`**: Fix P0 ring-eviction bug where LatestRemoteFrameStore::has_decodable_initial_frame() flipped false once the initial IDR aged out of the 96-frame queue on long-GOP streams, causing healthy P-frames after frame #96 to trigger false no_prog/orphan/udp_loss_pli storms and demote healthy 7ms LAN UDP to TCP within 5-9s
- **`net`**: Fix 4 stale Android guards in ws.rs blocking physical DNS bypass under Clash/Mihomo Fake-IP; align client UdpStateSyncFrame demotion cooldown (30s) and udp_demote_round with host without redundant IDR requests; widen Auto same-LAN physical headstart to 250ms and stop useless OS/VPN fallback & WARN spam on LAN ECONNREFUSED/EHOSTDOWN
- **`macos`**: Ensure macOS headless virtual display explicitly applies the requested 1920x1080 mode on online instead of inheriting persisted 4K (3840x2160) after reboot; harden mobile KuKu-GFX pending tile queue with 64/96 two-tier moveRect-safe coalescing/trimming to prevent transient GC pauses from tripping permanent tile_ring_overflow

### ✨ Improvements & Architecture
- **`transfer`**: Upgrade core file transfer queue to serial-per-host, bounded-parallel across hosts (up to 3 concurrent hosts) so slow relays never block LAN transfers; add 1-to-N Multi-Device Batch File Push modal and grouped batch queue cards with device-group quick select, cross-OS logical destination presets, overwrite/auto-rename/skip conflict policies (preserving SHA-256 instant dedup), single-stage upload reuse, safe auth-skip without PIN/TOTP dialog storms, relay N-x traffic warning, ephemeral connection cleanup, and one-click retry failed

### 📋 中文更新说明
- **[优化 · `transfer`]** 升级核心文件传输队列为「单主机串行、跨主机最多 3 路并发」，避免慢速中继设备阻塞局域网高速传输；新增「多设备分发 (1→N)」弹窗与队列批次分组视图，支持勾选多台在线设备或按自定义分组一键全选、跨平台逻辑目录（@downloads/KukuShare 与自定义子目录）、覆盖/自动重命名/跳过已存在策略（支持 SHA-256 秒传去重）、单次暂存多端复用、未解锁设备安全跳过不弹窗轰炸、中继 N 倍流量提醒、临时连接自动清理及失败一键重试
- **[修复 · `p2p`]** 修复客户端 96 帧环形视频队列滑出首个 IDR 关键帧后 has_decodable_initial_frame() 误翻回 false，导致 macOS 长 GOP 第 97 帧起所有健康 P 帧被误判为无进展/孤立分片并触发假丢包 PLI 风暴、在 5~9 秒内将健康 7ms 局域网 UDP 误降级到 TCP 的核心缺陷
- **[修复 · `net`]** 补齐 ws.rs 中 4 处旧 Android 物理 DNS 守卫以修复 Clash/Mihomo Fake-IP 下物理直连解析失败；对齐双向 UdpStateSyncFrame 30s 冷却与 udp_demote_round 轮次并移除多余关键帧请求；将同局域网自动直连抢跑窗口放宽至 250ms 并收敛同局域网 ECONNREFUSED/EHOSTDOWN 无意义 TUN 回退与告警刷屏
- **[修复 · `macos`]** 修复 macOS 无头自动虚拟显示器在重启后未显式强制应用请求的 1920x1080 模式而被 WindowServer 恢复为历史 4K（3840x2160）导致移动端编解码与带宽压力翻倍的问题；加固移动端 KuKu-GFX 待处理图块队列为 64/96 两级安全合并与 moveRect 保护裁剪，防止短暂 GC 停顿误触发永久 tile_ring_overflow 熔断

### 📦 Official Build Artifacts & Verification

- **Windows x64**: `KuKu-Remote-windows-x64-setup.exe`, `KuKu-Remote-windows-x64.msi`, `kuku-windows-x64.exe`, `kuku-remote-core-win-x64-0.1.9.048.exe.gz`
- **macOS Apple Silicon (`arm64`)**: `KuKu-Remote-0.1.9.048-arm64.dmg`, `KuKu-Remote-macos-arm64-0.1.9.048.app.tar.gz`, `kuku-darwin-arm64`, `kuku-remote-agent-darwin-arm64`
- **macOS Intel (`x86_64`)**: `KuKu-Remote-0.1.9.048-x64.dmg`, `KuKu-Remote-macos-x64-0.1.9.048.app.tar.gz`, `kuku-darwin-x64`, `kuku-remote-agent-darwin-x64`
- **Linux (`x86_64` & `aarch64`)**: `.deb`, `.AppImage`, `kuku-remote-core-linux-x64-0.1.9.048.gz`, static `kuku-remote-agent-*`, `kuku-linux-*`
- **Android (`arm64-v8a`, fixed release keystore SHA-256)**: `full`, `controller`, `agent` APKs
- **iOS / iPadOS 14+ (`arm64`)**: `KuKu-Remote-ios-arm64-unsigned.ipa`
- **Split UI OTA (`UIBundle`)**: `ui-bundle-0.1.9.048.tar.gz`
- **Verification**: Every binary and Split OTA archive is accompanied by `.sha256`, `SHA256SUMS.txt`, and GitHub Build Provenance Attestation.
