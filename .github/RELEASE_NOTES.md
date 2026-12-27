# KuKu Remote `v0.1.9.047` (2026-12-27)

**P2P Zero-Disconnect Path Migration, Multi-NIC VPN-Aware Punching & UDP Pacing Optimization & Fix Android VPN UDP bypass & host loss-PLI breaker, iOS status bar & landscape safe-area, mobile Turnstile refresh, and 2FA secret copy**  
*P2P 零断开路径热切、多网卡 VPN 感知打洞与 UDP 传输拥塞优化、修复 Android+VPN 局域网 P2P UDP 穿 TUN 与降级乒乓、iOS 状态栏与横屏异形屏避让、移动端 Turnstile 刷新与 2FA 密钥复制*

### 🐛 Bug Fixes
- **`p2p`**: Wire android_setsocknetwork physical NIC bypass into Android client KRP-UDP, stream, WAN punch, relay UDP, and physical DNS sockets when VPN tun0 is active; remove NET_CAPABILITY_NOT_VPN from Android KukuNetworkTopologyMonitor so live VPN toggles refresh topology; route host udp_loss_pli/udp_qos_health demotions through UdpEpochCircuitBreaker + UdpStateSyncFrame to stop 30s/60s/120s UDP-TCP ping-pong; guard LanDirect against single-sample handshake_rtt spikes and fix --no-default-features cloud.rs imports
- **`ios`**: Fix invisible white iOS status bar text in light mode and persistent system status bar over fullscreen remote desktop: enable UIViewControllerBasedStatusBarAppearance in package-ios-ipa.sh, swizzle preferredStatusBarStyle & harden primary TaoUIViewController prefersStatusBarHidden sync in ios_bridge.m + commands.rs, keep immersive bars across transient reconnects, and offset landscape edge keys/HUD/right rail/display switcher by safe-area insets
- **`auth`**: Fix mobile Cloudflare Turnstile refresh failures: sync CookieManager.setAcceptThirdPartyCookies(webView, true) into ci_setup_android_flavors.py and add an always-accessible Refresh button, cache-busting reload, 15s stall hint, and expired prompt to TurnstileEmbedWidget
- **`ui`**: Fix unselectable 2FA and host-connection TOTP Base32 secrets & recovery codes under global user-select:none by enabling text selection and adding copyTextSafe Copy buttons across TotpTwoFactorPanel, HostConnectionTotpPanel, 10-locale i18n, and KuKu Remote Lite

### ✨ Improvements & Architecture
- **`p2p`**: Rebuild P2P transport with zero-disconnect in-session PathManager: seamlessly migrate between relay, direct TCP, and direct UDP without dropping active port mappings, mic uplink, or lock state, backed by bidirectional UdpStateSyncFrame sync and live transport leg reporting across client shells
- **`p2p`**: Add multi-NIC SocketMux, 4-class VPN-aware route topology (including Android physical network binding and topology monitoring), keyed majority-vote STUN/NAT classification, and typed Trickle-ICE with per-target puncher budgets to improve direct P2P success and stability across complex NAT and VPN networks
- **`net`**: Add 5-class FrameScheduler, coupled 4-tuple congestion pacing, and bilateral UDP circuit breaker; restore KRP-UDP and media lanes cleanly on direct migration with widened old-leg RTT drain, verified by deterministic NAT simulation and end-to-end wire/migration regression tests

### 📋 中文更新说明
- **[优化 · `p2p`]** 重构 P2P 传输与零断开会话内路径迁移引擎（PathManager）：支持在保持端口映射、麦克风上行、远端锁屏等会话状态不中断的前提下，实现中继、直连 TCP 与直连 UDP 之间的无感热切，并完善双向 UdpStateSyncFrame 与多端实时传输链路状态读取
- **[优化 · `p2p`]** 新增多网卡 SocketMux、4 类 VPN 感知路由拓扑（含 Android 物理网卡绑定与网络拓扑监听）、带密钥多数表决 STUN/NAT 分类器及类型化 Trickle-ICE 分目标预算打洞，提升复杂 NAT 与 VPN 环境下的直连成功率与切换稳定性
- **[优化 · `net`]** 新增 5 级优先级 FrameScheduler、四元组耦合拥塞控速与双向 UDP 熔断保护，修复直连迁移时 KRP-UDP 与媒体通道恢复及高延迟旧链路数据排空问题，并补齐确定性 NAT 仿真与协议/端到端迁移回归测试
- **[修复 · `p2p`]** 修复 Android 开启 VPN 时客户端 KRP-UDP 视频、打洞、中继及物理 DNS 套接字漏接 android_setsocknetwork 导致局域网视频仍穿越 tun0 卡顿的问题，修复 Android 拓扑监听漏除 NET_CAPABILITY_NOT_VPN 导致运行中开关 VPN 不刷新网络纪元；将被控端 udp_loss_pli / udp_qos_health 降级接入双向 UdpEpochCircuitBreaker 与 UdpStateSyncFrame 消除 30s→60s→120s UDP/TCP 乒乓，并防止单次 handshake_rtt 毛刺误将同局域网降级为 WanP2pDirect（含无 cloud feature 三风味编译修复）
- **[修复 · `ios`]** 修复 iOS 浅色模式顶部状态栏白字不可见与远控全屏右上角系统状态栏未隐藏的问题：修正 package-ios-ipa.sh 将 UIViewControllerBasedStatusBarAppearance 设为 true 并移除强制暗色状态栏覆写，在 ios_bridge.m 补齐 preferredStatusBarStyle 主题同步、主窗口筛选、多类 VC swizzle 与旋转后状态栏隐藏同步，以及重连期间保持远控沉浸态；修复横屏左侧快捷键、顶部 HUD、右侧工具栏与屏幕切换器被刘海/灵动岛遮挡无法点击的问题
- **[修复 · `auth`]** 修复移动端无法刷新 Cloudflare 人机验证的问题：同步 Android 打包脚本 ci_setup_android_flavors.py 启用 WebView 第三方 Cookie（setAcceptThirdPartyCookies），为客户端内嵌 Turnstile 组件新增常驻手动刷新按钮、缓存穿透重载、15 秒卡顿提示与过期引导
- **[修复 · `ui`]** 修复 Windows 11 等桌面端启用账号 2FA 及主机本地连接 TOTP 时 Base32 验证器密钥与恢复码因全局禁用选中而无法选中复制的问题，补齐可选中样式与基于 copyTextSafe 的一键复制按钮（同步为 Lite 轻量版补齐密钥与恢复码复制按钮）

### 📦 Official Build Artifacts & Verification

- **Windows x64**: `KuKu-Remote-windows-x64-setup.exe`, `KuKu-Remote-windows-x64.msi`, `kuku-windows-x64.exe`
- **macOS Apple Silicon (`arm64`)**: `KuKu-Remote-0.1.9.047-arm64.dmg`, `kuku-darwin-arm64`, `kuku-remote-agent-darwin-arm64`
- **macOS Intel (`x86_64`)**: `KuKu-Remote-0.1.9.047-x64.dmg`, `kuku-darwin-x64`, `kuku-remote-agent-darwin-x64`
- **Linux (`x86_64` & `aarch64`)**: `.deb`, `.AppImage`, static `kuku-remote-agent-*`, `kuku-linux-*`
- **Android (`arm64-v8a`, fixed release keystore SHA-256)**: `full`, `controller`, `agent` APKs
- **iOS / iPadOS 14+ (`arm64`)**: `KuKu-Remote-ios-arm64-unsigned.ipa`
- **Verification**: Every binary and Split OTA archive is accompanied by `.sha256`, `SHA256SUMS.txt`, and GitHub Build Provenance Attestation.
