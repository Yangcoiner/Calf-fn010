# Intiface FN010 Bridge

让 [Intiface Central](https://intiface.com/) 支持 **FN010** 设备的改版。包含 Windows 和 Android 两个平台，界面与官方版完全一致，只是引擎里多编进了 FN010 协议处理器。

FN010 用的是私有 BLE 协议，官方 Intiface/buttplug 的 149 个协议里没有匹配的，改配置也没用——协议处理器是编进引擎二进制里的，所以必须重新编译引擎。这个项目就是把 FN010 编进去之后的结果。

---

## 产物一览

| 平台 | 文件 | 说明 |
|---|---|---|
| Windows | `intiface-engine-fn010-x64.exe` | 原生引擎（22.6 MB），配 `启动引擎.bat` 使用 |
| Windows | `fn010-bridge-desktop-v1.8-nofalsestop-x64.exe` | 桌面桥（带差值/联动/通道屏蔽，自绘界面） |
| Windows | 改过的 Intiface Central DLL | 替换 Intiface Central 安装目录下的同名 DLL |
| Android | `intiface-central-fn010-android.apk` | 带 FN010 的 Intiface Central，包名 `com.fn010.intiface_central` |
| Android | `fn010-bridge-v1.3-v4-100steps-debug.apk` | 自建桥（差值/联动），与官方版共存 |

---

## Android 版安装

1. 直接安装 `intiface-central-fn010-android.apk`
2. 包名是 `com.fn010.intiface_central`，**和官方版共存，不用卸载任何应用**
3. 应用名显示 **Intiface FN010 Bridge**
4. 自签名证书，首次安装系统可能提示"来源不明"，属正常

## Android 版用法

和官方 Intiface Central 一模一样：

1. 打开应用 → 启动引擎
2. Devices → Start Scanning
3. 找到 **FN010**（显示为 `ILLUSIONCLUB FN010 Belt Rider`）→ Connect
4. 用界面里的 **Vibrate** / **Oscillate** 滑条控制振动和伸缩

## Windows 原生引擎用法

双击 `启动引擎.bat`，然后让支持 buttplug 的软件连 `ws://127.0.0.1:12345`。

---

## FN010 协议

- BLE 服务 `ffee`，写特征 `ee01`，通知特征 `ee02`
- 握手：发 `AF 00`，设备回 `AF 00 03 01 00 64`（`0x03`=双通道，`0x64`=100 档）
- 控制帧：`AC <motor> <on> 00 01 <speed>`
  - motor `0x01` = 振动，`0x03` = 伸缩
  - speed `0x1F..0xFF` 线性映射 100 档
- 真机已验证：两个通道都能响应

---

## 编译方式

### 引擎 / Intiface Central

1. buttplug 源码（自取一份 buttplug-rs）里加入 `fn010.rs` + `fn010.yml`，并在 `protocol_impl/mod.rs` 注册
2. 拉 `intiface/intiface-central` 的 `v3.2.2+46` tag，只取 `rust/` 目录
3. `Cargo.toml` 里启用 `[patch.crates-io]` 指向上面的 buttplug 源码（版本必须完全一致）
4. Windows：`cargo build --release --lib` 生成 DLL，替换 Intiface Central 安装目录下的 `rust_lib_intiface_central.dll`（先备份原版）
5. Android：NDK r25c + `aarch64-linux-android` / `armv7-linux-androideabi` target，交叉编译 `.so`，再用 `repack_ic_apk.py` 替换官方 APK 里的库、改包名、重签

### 安卓打包踩坑

- `cargo check/build` 卡死：设 `CARGO_BUILD_JOBS=4`
- aws-lc 交叉编译要 `clang.exe`：PATH 加 NDK 的 `llvm/bin`，设 `CC_aarch64_linux_android`
- `windows-sys` 报 dlltool 找不到：PATH 里要用 Unix 风格路径（`/c/...`）
- 改包名必须同时改 smali **内容**里的点号和斜杠两种形式，只移动目录会崩
- 新旧 `.so` 的 29 个 frb/JNI 导出符号名要完全一致，否则 Dart 侧 ABI 不兼容

---

## 已知限制

- 原生引擎和 Intiface Central 里只有 Vibrate + Oscillate，没有桌面桥的差值 / 联动 / 单通道屏蔽逻辑
- 握手只发不校验
- 桌面桥 v1.8 有完整逻辑但用的是自绘界面
