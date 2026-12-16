# Intiface Central（FN010 版）— Android

带 FN010 协议的 Intiface Central 3.2.2+46 安卓包。官方版不支持 FN010，这个版本把 FN010 协议处理器编进了引擎，界面、连接方式与官方版完全一致。

## 文件

- `intiface-central-fn010-android.apk` — 安装用，137 MB
- `fn010.rs` / `fn010.yml` — FN010 协议处理器与设备配置（来自本地改过的 buttplug 树）
- `Cargo.toml.patch` — intiface-central rust 部分的 Cargo.toml（含 `[patch.crates-io]` 指向本地 buttplug 源码）
- `repack_ic_apk.py` — 官方 APK 解包/替换 so/改包名/重签的脚本

## 安装

包名是 `com.fn010.intiface_central`，和官方版（`com.nonpolynomial.intiface_central`）**共存**，不需要卸载任何应用。装好后应用名显示为 **Intiface FN010**。

签名是自签名证书 `CN=FN010 Central`，首次安装 Android 可能提示"来源不明"，属正常现象。

## 用法

和官方 Intiface Central 一样：打开 → 启动引擎 → Devices → Start Scanning → 找到 FN010 → Connect → 用界面里的 Vibrate / Oscillate 滑条控制。

## 协议细节

- BLE 服务 `ffee`，写特征 `ee01`，通知 `ee02`
- 握手 `AF 00` → 设备回 `AF 00 03 01 00 64`（0x03=双通道，0x64=100 档）
- 控制帧 `AC <motor> <on> 00 01 <speed>`，motor `0x01`=振动 / `0x03`=伸缩，speed `0x1F..0xFF` 线性 100 档
- 真机已验证：两个通道都能响应

## 编译方式（备忘）

1. 拉 `intiface/intiface-central` tag `v3.2.2+46` 的 `rust/` 目录
2. `Cargo.toml` 启用 `[patch.crates-io]`，指向改过（含 fn010）的 buttplug 源码目录，版本需完全匹配：
   buttplug_core 11.0.2 / buttplug_server 12.0.2 / buttplug_server_device_config 12.0.1 / intiface-engine 5.0.5
3. Android NDK r25c + rustup target `aarch64-linux-android` / `armv7-linux-androideabi`
4. 交叉编译 `.so`（注意 aws-lc 要 NDK 的 clang，windows-sys 要 mingw 的 dlltool 在 PATH 里）
5. 用 `repack_ic_apk.py` 替换官方 APK 里的 `librust_lib_intiface_central.so`，改包名重签

## 验证

- 新旧 so 的 29 个 flutter_rust_bridge/JNI 导出符号名完全一致（Dart 侧 ABI 兼容）
- apksigner 验签通过，ZIP 完整性通过
- 新 so 只依赖 libdl/libm/libc
