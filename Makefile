.DEFAULT_GOAL := all
.DELETE_ON_ERROR:

VERSION ?= $(shell if [ -f ../VERSION ]; then cat ../VERSION; else sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1; fi)
APP := finality-manager-qt
APP_ID := io.github.finalityframework.FinalityManager
APP_NAME := Finality Manager
BUILD_DIR ?= build
DIST_DIR ?= dist
PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin
DATADIR ?= $(PREFIX)/share
DOCDIR ?= $(DATADIR)/doc/FinalityManager
PKG_CONFIG ?= pkg-config
QMAKE ?= $(shell command -v qmake6 || command -v qmake)
CXX ?= c++
CARGO ?= cargo
PROFILE ?= release
CARGO_FLAGS ?= $(if $(filter release,$(PROFILE)),--release,)
CARGO_TARGET_DIR ?= $(abspath $(BUILD_DIR))/cargo
LOADER_JAR ?= $(firstword $(wildcard res/finality-loader-$(VERSION).jar))
TOP := $(abspath .)

WORK := $(BUILD_DIR)/make
PROGRAM := $(BUILD_DIR)/$(APP)
CARGO_BIN := $(CARGO_TARGET_DIR)/$(PROFILE)/$(APP)
PACKAGE_NAME := $(APP)-$(VERSION)-linux-$(shell uname -m)
RUST_STAMP := $(WORK)/cargo.stamp
RUST_SOURCES := Cargo.toml Cargo.lock build.rs $(wildcard src/*.rs) $(wildcard src/*.h) \
	$(wildcard src/*.cpp) $(wildcard qml/*.qml) $(wildcard qml/*.js) \
	$(wildcard res/icons/*.png) res/logo.png res/default-background.jpg \
	res/aoh2de.png res/aoh3.png res/noise.png res/en.properties \
	res/zh-CN.properties res/zh-TW.properties $(LOADER_JAR) \
	res/finality-api-*.jar $(wildcard ../VERSION) packaging/$(APP_ID).png

# Flatpak (flatpak-builder manifest in packaging/)
FLATPAK_BUILDER ?= flatpak-builder
FLATPAK_BUILD ?= $(abspath $(BUILD_DIR))/flatpak/build
FLATPAK_REPO ?= $(abspath $(BUILD_DIR))/flatpak/repo
FLATPAK_MANIFEST := packaging/$(APP_ID).yml
FLATPAK_BUNDLE := $(DIST_DIR)/$(APP)-$(VERSION)-$(shell uname -m).flatpak

# Windows x86_64 cross-compilation (mingw-w64 + Qt 6 for MinGW, built on Linux).
WIN_TARGET := x86_64-pc-windows-gnu
WIN_CROSS_PREFIX := x86_64-w64-mingw32-
WIN_CC ?= $(WIN_CROSS_PREFIX)gcc
WIN_CXX ?= $(WIN_CROSS_PREFIX)g++
WIN_AR ?= $(WIN_CROSS_PREFIX)ar
WIN_WINDRES ?= $(WIN_CROSS_PREFIX)windres
WIN_OBJDUMP ?= $(WIN_CROSS_PREFIX)objdump
MAKENSIS ?= makensis
WIN_DIR := $(BUILD_DIR)/windows-x86_64
WIN_WORK := $(WIN_DIR)/make
WIN_DEPLOY := $(WIN_DIR)/deploy
WIN_PROGRAM := $(WIN_DEPLOY)/$(APP).exe
WIN_DEPS ?= $(abspath $(BUILD_DIR))/win-deps/$(WIN_TARGET)
WIN_DEPS_STAMP := $(WIN_DEPS)/.prepared
WIN_WINE ?= $(shell command -v wine || command -v wine64)
WIN_QT_PREFIX ?=
WIN_QT ?= $(if $(WIN_QT_PREFIX),$(abspath $(WIN_QT_PREFIX)),$(WIN_DEPS)/qt)
WIN_TOOLCHAIN_BIN := $(WIN_DEPS)/toolchain/bin
WIN_CARGO_CC ?= $(WIN_TOOLCHAIN_BIN)/$(WIN_CROSS_PREFIX)gcc
WIN_CARGO_CXX ?= $(WIN_TOOLCHAIN_BIN)/$(WIN_CROSS_PREFIX)g++
WIN_QMAKE := $(WIN_DEPS)/qmake-win.sh
WIN_HOST_TOOLS := $(WIN_DEPS)/host-tools
WIN_MOC ?= $(WIN_HOST_TOOLS)/moc
WIN_RCC ?= $(WIN_HOST_TOOLS)/rcc
WIN_CARGO_TARGET_DIR ?= $(WIN_DIR)/cargo
WIN_CARGO_BIN := $(WIN_CARGO_TARGET_DIR)/$(WIN_TARGET)/$(PROFILE)/$(APP).exe
WIN_RUST_STAMP := $(WIN_WORK)/cargo.stamp
WIN_RESOURCES := packaging/windows.rc packaging/windows.manifest packaging/$(APP_ID).ico
WIN_PACKAGE_NAME := $(APP)-$(VERSION)-windows-x86_64
WIN_INSTALLER := $(DIST_DIR)/$(WIN_PACKAGE_NAME)-setup.exe

.PHONY: all test check-dependencies check-windows-dependencies windows windows-installer windows-dist \
	flatpak flatpak-install install tar.gz appimage arch deb dist clean distclean

all: $(PROGRAM)

check-dependencies:
	@test -n "$(QMAKE)" && "$(QMAKE)" -query QT_VERSION >/dev/null || { echo "error: qmake6 (Qt 6 development tools) not found" >&2; exit 1; }
	@v=$$("$(QMAKE)" -query QT_VERSION 2>/dev/null) || { echo "error: could not query Qt version from $(QMAKE)" >&2; exit 1; }; \
		major=$${v%%.*}; rest=$${v#*.}; minor=$${rest%%.*}; \
		if [ "$$major" -lt 6 ] || { [ "$$major" -eq 6 ] && [ "$$minor" -lt 8 ]; }; then \
			echo "error: Qt 6.8 or newer is required (found $$v)" >&2; exit 1; \
		fi
	@command -v "$(CARGO)" >/dev/null || { echo "error: cargo (Rust toolchain) not found" >&2; exit 1; }
	@command -v "$(CXX)" >/dev/null || { echo "error: C++ compiler not found" >&2; exit 1; }
	@test -n "$(LOADER_JAR)" && test -f "$(LOADER_JAR)" || { echo "error: loader JAR not found; run ../sync-dependencies.sh or set LOADER_JAR" >&2; exit 1; }

check-windows-dependencies:
	@command -v "$(CARGO)" >/dev/null || { echo "error: cargo (Rust toolchain) not found" >&2; exit 1; }
	@command -v "$(WIN_CXX)" >/dev/null || { echo "error: $(WIN_CXX) (mingw-w64 cross compiler) not found" >&2; exit 1; }
	@command -v curl >/dev/null || { echo "error: curl is required for Windows dependencies" >&2; exit 1; }
	@command -v 7z >/dev/null || command -v 7zz >/dev/null || { echo "error: 7z is required for Windows dependencies" >&2; exit 1; }
	@command -v python3 >/dev/null || { echo "error: python3 is required for Windows deployment" >&2; exit 1; }

$(WORK):
	mkdir -p "$@"

$(RUST_STAMP): $(RUST_SOURCES) Makefile | $(WORK) check-dependencies
	env CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" QMAKE="$(QMAKE)" \
		LOADER_JAR="$(abspath $(LOADER_JAR))" \
		$(CARGO) build $(CARGO_FLAGS) --bin $(APP)
	touch "$@"

$(PROGRAM): $(RUST_STAMP)
	@test -f "$(CARGO_BIN)" || { echo "error: missing $(CARGO_BIN) after cargo build" >&2; exit 1; }
	cp -f "$(CARGO_BIN)" "$@"

# ---------------------------------------------------------------------------
# Windows x86_64 cross-build
# ---------------------------------------------------------------------------
$(WIN_DEPS_STAMP): scripts/prepare-windows-deps.sh Makefile | check-windows-dependencies
	HOST_QMAKE="$(QMAKE)" scripts/prepare-windows-deps.sh "$(WIN_DEPS)" "$(WIN_QT_PREFIX)"
	touch "$@"

$(WIN_WORK):
	mkdir -p "$@"

$(WIN_RUST_STAMP): $(RUST_SOURCES) Makefile Cargo.lock $(WIN_RESOURCES) $(WIN_DEPS_STAMP) | $(WIN_WORK)
	@set -eu; \
		keeper=""; \
		cleanup() { if [ -n "$$keeper" ]; then kill "$$keeper" 2>/dev/null || true; wait "$$keeper" 2>/dev/null || true; fi; }; \
		trap cleanup EXIT INT TERM; \
		if [ -n "$(WIN_WINE)" ] && [ -f "$(WIN_MOC)" ] && grep -q wine "$(WIN_MOC)"; then \
			env WINEDEBUG=-all WINEPATH="$(WIN_DEPS)/runtime" "$(WIN_WINE)" cmd /c exit >/dev/null 2>&1 || true; \
			env WINEDEBUG=-all WINEPATH="$(WIN_DEPS)/runtime" "$(WIN_WINE)" cmd /c "ping -n 3600 127.0.0.1 > nul" >/dev/null 2>&1 & \
			keeper=$$!; \
			sleep 1; \
		fi; \
		env CARGO_TARGET_DIR="$(WIN_CARGO_TARGET_DIR)" \
			QMAKE="$(WIN_QMAKE)" \
			WINDRES="$(WIN_WINDRES)" \
			LOADER_JAR="$(abspath $(LOADER_JAR))" \
			CC_x86_64_pc_windows_gnu="$(WIN_CARGO_CC)" \
			CXX_x86_64_pc_windows_gnu="$(WIN_CARGO_CXX)" \
			AR_x86_64_pc_windows_gnu="$(WIN_AR)" \
			CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$(WIN_CARGO_CXX)" \
			$(CARGO) build $(CARGO_FLAGS) --target $(WIN_TARGET) --bin $(APP)
	@touch "$@"

$(WIN_CARGO_BIN): $(WIN_RUST_STAMP)
	@test -f "$@" || { echo "error: missing $@ after cargo build" >&2; exit 1; }

$(WIN_PROGRAM): $(WIN_CARGO_BIN) $(WIN_DEPS_STAMP) scripts/deploy-windows-runtime.py
	rm -rf -- "$(WIN_DEPLOY)"
	mkdir -p "$(WIN_DEPLOY)/platforms" "$(WIN_DEPLOY)/styles" "$(WIN_DEPLOY)/imageformats"
	cp "$(WIN_CARGO_BIN)" "$(WIN_DEPLOY)/"
	@set -eu; \
		qt_root="$(WIN_QT)"; \
		if [ -d "$$qt_root/ucrt64/bin" ]; then qt_root="$$qt_root/ucrt64"; fi; \
		if [ -d "$$qt_root/mingw64/bin" ]; then qt_root="$$qt_root/mingw64"; fi; \
		qt_plugins="$$qt_root/plugins"; \
		if [ ! -d "$$qt_plugins" ]; then qt_plugins="$$qt_root/share/qt6/plugins"; fi; \
		qt_qml="$$qt_root/qml"; \
		if [ ! -d "$$qt_qml" ]; then qt_qml="$$qt_root/share/qt6/qml"; fi; \
		printf '%s\n' '[Paths]' 'Prefix=.' 'Plugins=.' 'QmlImports=qml' > "$(WIN_DEPLOY)/qt.conf"; \
		for dll in Qt6Core Qt6Gui Qt6Qml Qt6QmlCore Qt6QmlModels Qt6QmlMeta Qt6QmlWorkerScript \
			Qt6Network Qt6OpenGL Qt6Quick Qt6QuickControls2 Qt6QuickControls2Impl \
			Qt6QuickControls2Basic Qt6QuickControls2BasicStyleImpl \
			Qt6QuickControls2Fusion Qt6QuickControls2FusionStyleImpl \
			Qt6QuickControls2FluentWinUI3 Qt6QuickControls2FluentWinUI3StyleImpl \
			Qt6QuickControls2Windows Qt6QuickControls2WindowsStyleImpl \
			Qt6QuickTemplates2 Qt6QuickLayouts Qt6QuickDialogs2 Qt6QuickDialogs2QuickImpl \
			Qt6QuickDialogs2Utils Qt6QuickEffects Qt6QuickShapes Qt6Svg Qt6DBus Qt6Concurrent; do \
			if [ -f "$$qt_root/bin/$$dll.dll" ]; then cp "$$qt_root/bin/$$dll.dll" "$(WIN_DEPLOY)/"; fi; \
		done; \
		for plugin in platforms/qwindows.dll platforms/qdirect2d.dll platforms/qoffscreen.dll \
			styles/qmodernwindowsstyle.dll \
			imageformats/qgif.dll imageformats/qico.dll imageformats/qjpeg.dll imageformats/qsvg.dll \
			iconengines/qsvgicon.dll; do \
			if [ -f "$$qt_plugins/$$plugin" ]; then \
				mkdir -p "$(WIN_DEPLOY)/$$(dirname "$$plugin")"; \
				cp "$$qt_plugins/$$plugin" "$(WIN_DEPLOY)/$$plugin"; \
			fi; \
		done; \
		for plugindir in tls; do \
			if [ -d "$$qt_plugins/$$plugindir" ]; then \
				cp -a "$$qt_plugins/$$plugindir" "$(WIN_DEPLOY)/"; \
			fi; \
		done; \
		if [ -d "$$qt_qml" ]; then cp -a "$$qt_qml" "$(WIN_DEPLOY)/qml"; fi; \
		rm -rf "$(WIN_DEPLOY)/qml/QtQuick3D"; \
		cp "$(WIN_DEPS)/runtime/"*.dll "$(WIN_DEPLOY)/"; \
		OBJDUMP="$(WIN_OBJDUMP)" python3 scripts/deploy-windows-runtime.py \
			"$(WIN_DEPLOY)" "$$qt_root/bin" "$(WIN_DEPS)/runtime"

windows: $(WIN_PROGRAM)

$(WIN_INSTALLER): windows packaging/windows-installer.nsi packaging/$(APP_ID).ico
	@command -v "$(MAKENSIS)" >/dev/null || { echo "error: makensis (NSIS) is not installed" >&2; exit 1; }
	mkdir -p "$(DIST_DIR)"
	"$(MAKENSIS)" -V2 -NOCD -INPUTCHARSET UTF8 \
		-DAPP_VERSION="$(VERSION)" \
		-DSOURCE_DIR="$(abspath $(WIN_DEPLOY))" \
		-DOUTFILE="$(abspath $@)" \
		-DICON_FILE="$(abspath packaging/$(APP_ID).ico)" \
		packaging/windows-installer.nsi

windows-installer: $(WIN_INSTALLER)

windows-dist: windows-installer

# ---------------------------------------------------------------------------
# Tests and Linux packaging
# ---------------------------------------------------------------------------
test: | check-dependencies
	env CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" QMAKE="$(QMAKE)" \
		LOADER_JAR="$(abspath $(LOADER_JAR))" \
		$(CARGO) test $(CARGO_FLAGS)

install: $(PROGRAM)
	install -Dm755 "$(PROGRAM)" "$(DESTDIR)$(BINDIR)/$(APP)"
	install -Dm644 "packaging/$(APP_ID).desktop" "$(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop"
	install -Dm644 "packaging/$(APP_ID).metainfo.xml" "$(DESTDIR)$(DATADIR)/metainfo/$(APP_ID).metainfo.xml"
	install -Dm644 "packaging/$(APP_ID).png" "$(DESTDIR)$(DATADIR)/icons/hicolor/256x256/apps/$(APP_ID).png"
	install -Dm644 README.md "$(DESTDIR)$(DOCDIR)/README.md"

tar.gz: $(PROGRAM)
	mkdir -p "$(DIST_DIR)"
	@set -eu; stage=$$(mktemp -d); trap 'rm -rf -- "$$stage"' EXIT; \
		$(MAKE) install DESTDIR="$$stage/$(PACKAGE_NAME)" PREFIX= BINDIR=/bin DATADIR=/share DOCDIR=/share/doc/FinalityManager; \
		tar -C "$$stage" -czf "$(DIST_DIR)/$(PACKAGE_NAME).tar.gz" "$(PACKAGE_NAME)"

appimage: $(PROGRAM)
	MAKE="$(MAKE)" QMAKE="$(QMAKE)" LOADER_JAR="$(abspath $(LOADER_JAR))" \
		packaging/package-appimage.sh "$(BUILD_DIR)" "$(DIST_DIR)/$(APP)-$(VERSION)-$(shell uname -m).AppImage"

arch:
	mkdir -p "$(DIST_DIR)"
	PACKAGE_OUTPUT="$(abspath $(DIST_DIR))" LOADER_JAR="$(abspath $(LOADER_JAR))" \
		packaging/package.sh arch

deb:
	mkdir -p "$(DIST_DIR)"
	DIST_DIR="$(abspath $(DIST_DIR))" LOADER_JAR="$(abspath $(LOADER_JAR))" QMAKE="$(QMAKE)" \
		packaging/package-deb.sh

flatpak:
	@command -v "$(FLATPAK_BUILDER)" >/dev/null || { echo "error: flatpak-builder is not installed" >&2; exit 1; }
	@command -v flatpak >/dev/null || { echo "error: flatpak is not installed" >&2; exit 1; }
	mkdir -p "$(FLATPAK_BUILD)" "$(FLATPAK_REPO)" "$(DIST_DIR)"
	"$(FLATPAK_BUILDER)" --force-clean --user --install-deps-from=flathub \
		--repo="$(FLATPAK_REPO)" "$(FLATPAK_BUILD)" "$(FLATPAK_MANIFEST)"
	flatpak build-bundle "$(FLATPAK_REPO)" "$(FLATPAK_BUNDLE)" "$(APP_ID)"

flatpak-install: flatpak
	flatpak install --user -y --reinstall "$(FLATPAK_BUNDLE)"

dist: tar.gz appimage arch deb flatpak

clean:
	$(RM) -r -- "$(WORK)" "$(CARGO_TARGET_DIR)" "$(WIN_WORK)" "$(WIN_CARGO_TARGET_DIR)" \
		"$(WIN_DEPLOY)" "$(WIN_DIR)/package" "$(abspath $(BUILD_DIR))/flatpak"
	$(RM) -- "$(PROGRAM)"

distclean: clean
	$(RM) -r -- "$(WIN_DEPS)"
