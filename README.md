# Finality Manager Qt

Finality Manager Qt 是 Age of History II Definitive Edition 与 Age of History 3 的
桌面管理器，用于管理游戏实例、播放列表和模组，并内置 Finality Loader JAR。
应用逻辑、配置、模组/播放列表读写、进程管理与界面桥接全部使用 Rust 编写，
通过 CXX-Qt 注册为 QML 单例。Windows 上使用 Qt Quick Controls 的
**FluentWinUI3** 风格（Qt 6.8+）；Linux 上因 FluentWinUI3 不可用，自动回退到
重写前使用的 **Basic** 风格与配色。

## 功能

- 自动检测本地游戏目录（游戏根目录或 SteamLibrary）与 Steam 安装；Steam 游戏
  通过 `appmanifest_*.acf` 识别，手动添加时可选择 Age of History 3 或
  Age of History 2 DE。
- 管理多个游戏实例与多人实例（`multi.jar`），重命名、删除实例并记住当前实例。
- 每个实例的播放列表保存在 `<instance>/.finality/manager/playlists.properties`，
  可在模组编辑器中搜索、按来源/启用状态筛选并批量启用/禁用模组。
- 启动游戏时应用播放列表（同步 `settings/ModsOff.txt` 与 `modlist.txt`），
  支持 Android 构建（设置 SDK 路径后传入 `ANDROID_HOME` / `ANDROID_SDK_ROOT`）、
  生成模组列表与跨平台启动脚本（`launch.sh`、`launch.bat`、`launch.ps1`）。
- 实时日志窗口与历史日志列表，支持自动滚动和终止游戏进程。
- 外观设置：系统/浅色/深色主题、过渡动画、自定义背景图片与恢复默认背景。
- 界面语言：简体中文、繁體中文、English。

## 架构

- `src/main.rs`：Rust 程序入口，Windows 设置 FluentWinUI3、Linux 回退 Basic
  风格，处理 Linux 平台主题与 `QQmlApplicationEngine` 加载。
- `src/controller.rs`：CXX-Qt 暴露给 QML 的 `Manager` 单例控制器，负责属性、
  实例/播放列表/模组/日志/外观操作以及 Java 子进程的异步读取与状态通知。
- `src/config.rs`、`src/keyfile.rs`：`.finality-manager.properties` 与 GLib
  KeyFile 兼容格式读写。
- `src/settings.rs`、`src/platform.rs`、`src/mods.rs`、`src/playlists.rs`：
  偏好设置、Steam/Java 探测、模组扫描与播放列表逻辑的 Rust 实现。
- `src/i18n.rs`：内嵌 `res/*.properties` 翻译表。
- `src/qt_helpers.cpp`：仅用于 QSettings/QDesktopServices/图标字体等 cxx-qt-lib
  未覆盖的小型平台封装，不包含界面或业务逻辑。
- `qml/`：界面包含主窗口、侧边栏、实例页、管理页、模组编辑器、设置页与
  实时日志窗口；按平台切换 FluentWinUI3 与原有的 Basic 风格外观。
- `packaging/`：Flatpak 清单、AppStream 元数据、Arch PKGBUILD、Debian 打包脚本、
  AppImage 脚本与 Windows NSIS 安装程序。

## 构建与运行

需要 Rust 1.85+、C++17 编译器、`qmake6` 以及 Qt 6.8 或更新版本（Qml、Quick、
QuickControls2、QuickDialogs2、QuickLayouts、QuickEffects）。首次构建会从
crates.io 下载 CXX-Qt 等依赖。

```sh
make -j
./build/finality-manager-qt
```

`make` 会调用 Cargo 构建 Rust 逻辑、QML 模块与最终可执行文件，产物位于
`build/finality-manager-qt`。QML、图标、背景与默认翻译会编译进可执行文件，
Loader JAR 也由 Rust 内嵌；可通过 `LOADER_JAR=/path/to/finality-loader.jar`
覆盖内嵌的 Loader。运行 `make test` 会执行 Rust 单元测试。

应用可在包含 `.finality-manager.properties` 的目录中运行以使用已有配置；
播放列表保存在各游戏目录的 `.finality/manager/` 下。

## Windows 交叉编译

在 Linux 上使用 mingw-w64 交叉编译 64 位 Windows 版本（Rust 逻辑、QML 控制器和
Qt Quick 前端均交叉编译）。Windows 构建统一使用 **MSVCRT**（`msvcrt.dll`），
应用、CXX-Qt、Rust 标准库与 Qt 均使用同一套 C 运行时，避免混用 MSVCRT 和 UCRT
导致真实 Windows 上的堆损坏。需要 Rust 的 `x86_64-pc-windows-gnu` 目标、
`x86_64-w64-mingw32-gcc/g++/ar/objdump/windres`、`curl`、`python3`、`7z`、`zstd`、
NSIS `makensis`，以及宿主 Qt 6.8+ 工具（宿主 Qt 版本与目标 Qt 不同时需要 `wine`）。

```sh
rustup target add x86_64-pc-windows-gnu
make windows        # 输出 build/windows-x86_64/deploy/finality-manager-qt.exe
make windows-dist   # 输出 dist/finality-manager-qt-1.0.0-windows-x86_64-setup.exe
```

`scripts/prepare-windows-deps.sh` 会准备：

- 一致的 MSVCRT 交叉工具链包装脚本：原生 MSVCRT 工具链直接转发；默认生成
  UCRT 的工具链（例如 Arch 的 mingw-w64）会自动下载 MSYS2 `mingw64` 的 MSVCRT
  头文件、CRT 库和运行时作为 overlay，包装编译器强制使用 MSVCRT 编译与链接。
- 官方 Qt 6.8.2 MinGW（MSVCRT）包（qtbase、qtdeclarative、qttools、qtsvg）；
  如果 `WIN_QT_PREFIX` 指向的 Qt 使用 UCRT 会被拒绝。
- 配套的 MSVCRT MinGW 运行时 DLL，以及 `qmake-win.sh` 与
  moc/rcc/qmlcachegen/qmltyperegistrar 包装脚本。

部署目录包含 Qt 运行时、QML 模块（含 `FluentWinUI3` 与 `QtQuick.Effects`）、
平台/样式/图像插件、`qt.conf` 与 MinGW 运行时。`scripts/deploy-windows-runtime.py`
会递归检查 PE 导入、复制缺失的非系统 DLL，并在部署目录混用 MSVCRT 与 UCRT
或缺少依赖时直接报错。`build.rs` 在 Windows 目标下调用 `windres` 嵌入应用图标、
版本信息、Common Controls v6 清单、PerMonitorV2 DPI 感知和长路径支持。
Windows 版本启用 `FluentWinUI3` 风格（Qt 控件回退样式为 `Basic`）；Linux 版本
默认直接使用原有的 `Basic` 风格与配色。可通过 `FINALITY_QT_STYLE` 环境变量覆盖。

可选变量：`WIN_QT_PREFIX=/path/to/Qt/6.8.2/mingw_64` 使用已有的 MSVCRT Qt 目录，
`WIN_DEPS=/path` 指定依赖目录，`MSYS2_MINGW64_REPO` 调整 MSYS2 overlay 仓库，
`make windows-installer` 仅重新生成 NSIS 安装包。

## GitHub Actions 自动构建

仓库包含 `.github/workflows/build.yml`，在推送到 `master`/`main`、标签 `v*`、
Pull Request 以及手动触发时自动构建：

- Linux 作业：安装 Qt 6.8.2，运行 `make`、`make test`，构建 `tar.gz` 与 deb
  软件包并上传产物。
- Windows 作业：使用 MSVCRT mingw-w64 工具链交叉编译，准备 Qt 6.8.2 MSVCRT
  Windows 依赖，运行 `make windows-dist` 并上传 NSIS 安装程序。

## Linux 打包

各格式可单独构建，产物写入 `dist/`：

```sh
make tar.gz      # finality-manager-qt-1.0.0-linux-<arch>.tar.gz
make appimage    # finality-manager-qt-1.0.0-<arch>.AppImage（需 appimagetool 与 Qt 6）
make arch        # Arch/CachyOS .pkg.tar.zst（需 makepkg，以普通用户运行）
make deb         # finality-manager-qt_1.0.0_<arch>.deb（纯 ar/tar 生成，无需 dpkg）
make flatpak     # finality-manager-qt-1.0.0-<arch>.flatpak（需 flatpak-builder）
make dist        # 依次构建 tar.gz/appimage/arch/deb/flatpak
```

也可以使用 `packaging/package.sh {deb|arch|appimage|flatpak}`。
可设置 `LOADER_JAR` 覆盖内嵌 Loader，`DIST_DIR`/`PACKAGE_OUTPUT` 指定输出目录，
`PACKAGE_JOBS` 限制并行度。

- **deb**：`packaging/package-deb.sh` 使用 `make install DESTDIR=...` 暂存文件并生成
  `control`、`md5sums`、`data.tar.gz` 与 `control.tar.gz`，通过 `ar` 组装 `.deb`。
  旧版 Debian 容器可用 `packaging/Dockerfile.debian` 构建（需要 Rust 与 Qt 6.8+）。
- **arch**：`packaging/PKGBUILD` 从源码压缩包用 `make` 构建并安装桌面文件、
  AppStream 元数据与 256x256 图标。
- **appimage**：`packaging/package-appimage.sh` 直接复制 Qt 插件、QML 模块（含
  QtQuick.Effects 等）、翻译与 `ldd` 依赖，无需 linuxdeploy。
- **flatpak**：`packaging/io.github.finalityframework.FinalityManager.yml` 使用
  `org.kde.Platform`/`org.kde.Sdk` 6.10 与 Rust SDK 扩展，从源码构建。
  `make flatpak-install` 可安装到当前用户。

## 许可

共享组件沿用现有管理器的 GPLv3 许可（见 `../finality-manager2/LICENSE`）。
