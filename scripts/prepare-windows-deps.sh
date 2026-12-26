#!/usr/bin/env bash
# Prepare the dependencies needed to cross-compile Finality Manager Qt for
# x86_64-pc-windows-gnu:
#   * a consistent MSVCRT toolchain wrapper (UCRT-default cross compilers get
#     the MSYS2 mingw64 headers/CRT/runtime as an MSVCRT overlay)
#   * the official MSVCRT Qt 6 MinGW packages (qtbase, qtdeclarative, qttools,
#     qtsvg)
#   * matching MinGW runtime DLLs for the deploy directory
#   * qmake/moc/rcc/qmlcachegen/qmltyperegistrar wrappers used by CXX-Qt
#
# Usage: scripts/prepare-windows-deps.sh PREFIX [QT_WIN_PREFIX]
set -euo pipefail

usage() {
    printf 'Usage: %s PREFIX [QT_WIN_PREFIX]\n' "$0" >&2
    exit 2
}
(( $# >= 1 )) || usage

prefix=$(realpath -m -- "$1")
qt_override=${2:-${QT_WIN_PREFIX:-}}
if [[ -n $qt_override ]]; then
    qt_override=$(realpath -m -- "$qt_override")
else
    qt_override=/nonexistent
fi

MSYS2_MINGW64_REPO=${MSYS2_MINGW64_REPO:-https://repo.msys2.org/mingw/mingw64}
QT_VERSION=${QT_VERSION:-6.8.2}
QT_BUILD_TAG=${QT_BUILD_TAG:-6.8.2-0-202501260838}
QT_REPO_BASE=${QT_REPO_BASE:-https://download.qt.io/online/qtsdkrepository/windows_x86/desktop/qt6_682/qt6_682/qt.qt6.682.win64_mingw}
CROSS_PREFIX=${CROSS_PREFIX:-x86_64-w64-mingw32}
real_cc=${CROSS_CC:-${CROSS_PREFIX}-gcc}
real_cxx=${CROSS_CXX:-${CROSS_PREFIX}-g++}
CROSS_AR=${CROSS_AR:-${CROSS_PREFIX}-ar}
CROSS_OBJDUMP=${CROSS_OBJDUMP:-${CROSS_PREFIX}-objdump}
CROSS_CC=$real_cc
CROSS_CXX=$real_cxx

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
escape_single() { printf '%s' "$1" | sed "s/'/'\\\\''/g"; }

download_file() {
    local url=$1
    local destination=$2
    mkdir -p "$(dirname "$destination")"
    curl -fsSL --retry 5 --retry-all-errors --retry-delay 2 \
        -o "$destination.part" "$url" || die "failed to download $url"
    mv -f "$destination.part" "$destination"
}

have curl || die "curl is required"
have python3 || die "python3 is required"
SEVENZIP=$(command -v 7z || command -v 7zz || true)
[[ -n $SEVENZIP ]] || die "7z (7-Zip) is required to extract archives"
have "$real_cc" || die "$real_cc not found (install a mingw-w64 x86_64 cross compiler)"
have "$real_cxx" || die "$real_cxx not found"
have "$CROSS_AR" || die "$CROSS_AR not found"
have "$CROSS_OBJDUMP" || die "$CROSS_OBJDUMP not found"

detect_binary_crt() {
    local binary=$1
    local imports
    imports=$("$CROSS_OBJDUMP" -p "$binary" 2>/dev/null | sed -n 's/.*DLL Name: //p') || return 1
    if grep -qiE '^(api-ms-win-crt|ucrtbase)' <<<"$imports"; then
        printf 'ucrt\n'
    elif grep -qi '^msvcrt\.dll$' <<<"$imports"; then
        printf 'msvcrt\n'
    else
        return 1
    fi
}

probe_compiler_crt() {
    local compiler=$1
    local probe_dir probe_imports result
    probe_dir=$(mktemp -d)
    printf 'int main(void) { return 0; }\n' > "$probe_dir/probe.c"
    if ! "$compiler" "$probe_dir/probe.c" -o "$probe_dir/probe.exe" >/dev/null 2>&1; then
        rm -rf -- "$probe_dir"
        die "failed to compile a test program with $compiler"
    fi
    probe_imports=$("$CROSS_OBJDUMP" -p "$probe_dir/probe.exe" | sed -n 's/.*DLL Name: //p')
    rm -rf -- "$probe_dir"
    if grep -qiE '^(api-ms-win-crt|ucrtbase)' <<<"$probe_imports"; then
        result=ucrt
    elif grep -qi '^msvcrt\.dll$' <<<"$probe_imports"; then
        result=msvcrt
    else
        die "could not determine the MinGW C runtime used by $compiler"
    fi
    printf '%s\n' "$result"
}

# ---------------------------------------------------------------------------
# The complete Windows build (application, CXX-Qt and Qt) must use MSVCRT.
# Mixing UCRT and MSVCRT causes heap corruption on real Windows, and the
# MSYS2 UCRT Qt packages also misbehave under Wine. Toolchains that default to
# UCRT (Arch's mingw-w64) get a self-contained MSVCRT overlay from the MSYS2
# mingw64 packages.
# ---------------------------------------------------------------------------
original_crt=$(probe_compiler_crt "$real_cc")
msvcrt_overlay=
if [[ $original_crt == ucrt ]]; then
    have zstd || die "zstd is required to extract MSYS2 mingw64 CRT packages"
    msys_cache="$prefix/downloads/msys2-mingw64"
    db_archive="$msys_cache/mingw64.db.tar.zst"
    db_extract="$msys_cache/db-extract"
    packages_file="$msys_cache/packages.txt"
    marker="$prefix/msvcrt/.msys2-packages"
    mkdir -p "$msys_cache"
    if [[ ! -s $db_archive ]]; then
        download_file "$MSYS2_MINGW64_REPO/mingw64.db.tar.zst" "$db_archive"
    fi
    rm -rf -- "$db_extract"
    mkdir -p "$db_extract/db"
    "$SEVENZIP" x -y -o"$db_extract" "$db_archive" >/dev/null
    tar -xf "$db_extract/mingw64.db.tar" -C "$db_extract/db"
    python3 - "$db_extract/db" > "$packages_file" <<'PY'
import os
import re
import sys

db = sys.argv[1]
packages = {}
for root, _dirs, files in os.walk(db):
    if "desc" not in files:
        continue
    text = open(os.path.join(root, "desc"), errors="replace").read()

    def field(name):
        match = re.search(r"%{}%\n([^\n]*)".format(name), text)
        return match.group(1) if match else ""

    packages[field("NAME")] = {
        "file": field("FILENAME"),
        "sha256": field("SHA256SUM"),
    }

roots = [
    "mingw-w64-x86_64-headers",
    "mingw-w64-x86_64-crt",
    "mingw-w64-x86_64-winpthreads",
    "mingw-w64-x86_64-libwinpthread",
    "mingw-w64-x86_64-libstdc++",
    "mingw-w64-x86_64-libgcc",
    "mingw-w64-x86_64-gcc",
]
missing = [name for name in roots if name not in packages]
if missing:
    print("missing MSYS2 mingw64 packages: " + ", ".join(missing), file=sys.stderr)
    sys.exit(1)
for name in roots:
    package = packages[name]
    print("{} {}".format(package["file"], package["sha256"]))
PY
    wanted=$(cat "$packages_file")
    if [[ ! -f $prefix/msvcrt/mingw64/include/_mingw.h || ! -f $marker || "$(cat "$marker" 2>/dev/null)" != "$wanted" ]]; then
        rm -rf -- "$prefix/msvcrt"
        mkdir -p "$prefix/msvcrt"
        while read -r package_file package_sha; do
            [[ -n $package_file ]] || continue
            path="$msys_cache/$package_file"
            if [[ ! -s $path ]] || ! printf '%s  %s\n' "$package_sha" "$path" | sha256sum -c - >/dev/null 2>&1; then
                download_file "$MSYS2_MINGW64_REPO/$package_file" "$path"
                printf '%s  %s\n' "$package_sha" "$path" | sha256sum -c - >/dev/null \
                    || die "checksum mismatch for $package_file"
            fi
            tar --zstd -xf "$path" -C "$prefix/msvcrt"
        done <<<"$wanted"
        printf '%s\n' "$wanted" > "$marker"
    fi
    msvcrt_overlay="$prefix/msvcrt/mingw64"
fi

toolchain_dir="$prefix/toolchain/bin"
mkdir -p "$toolchain_dir"
if [[ -n $msvcrt_overlay ]]; then
    real_gcc_version=$("$real_cxx" -dumpversion | tr -d '\r\n')
    overlay_gcc_version=$(find "$msvcrt_overlay/lib/gcc/${CROSS_PREFIX}" -mindepth 1 -maxdepth 1 -type d -printf '%f\n' 2>/dev/null | sort -V | tail -n1)
    [[ -n $overlay_gcc_version ]] || die "MSYS2 mingw64 GCC libraries are missing from $msvcrt_overlay"
    if [[ ${real_gcc_version%.*} != ${overlay_gcc_version%.*} ]]; then
        die "MSYS2 mingw64 GCC $overlay_gcc_version does not match the host cross GCC $real_gcc_version"
    fi
    overlay_gcc_dir="$msvcrt_overlay/lib/gcc/${CROSS_PREFIX}/${overlay_gcc_version}"
    overlay_cxx_dir="$msvcrt_overlay/include/c++/${overlay_gcc_version}"
    [[ -f $msvcrt_overlay/include/_mingw.h && -d $overlay_cxx_dir && -d $overlay_gcc_dir/include \
        && -f $msvcrt_overlay/lib/libmsvcrt.a && -f $msvcrt_overlay/lib/libwinpthread.a \
        && -f $msvcrt_overlay/lib/libstdc++.a && -f $overlay_gcc_dir/libgcc.a ]] \
        || die "MSYS2 mingw64 MSVCRT overlay is incomplete under $msvcrt_overlay"
    for compiler in gcc g++; do
        if [[ $compiler == gcc ]]; then
            cxx_flags=
            stdinc=-nostdinc
        else
            cxx_flags="-nostdinc++ -isystem '$(escape_single "$overlay_cxx_dir")' -isystem '$(escape_single "$overlay_cxx_dir/${CROSS_PREFIX}")' -isystem '$(escape_single "$overlay_cxx_dir/backward")'"
            stdinc="-nostdinc $cxx_flags"
        fi
        real_compiler=$real_cc
        [[ $compiler == g++ ]] && real_compiler=$real_cxx
        cat > "$toolchain_dir/${CROSS_PREFIX}-${compiler}" <<WRAPPER
#!/usr/bin/env bash
set -e
args=()
i=1
while (( i <= \$# )); do
    arg=\${!i}
    case "\$arg" in
        -I/usr/${CROSS_PREFIX}/include|-I/usr/${CROSS_PREFIX}/include/*|-isystem/usr/${CROSS_PREFIX}/include|-isystem/usr/${CROSS_PREFIX}/include/*)
            i=\$((i + 1))
            continue
            ;;
        -I|-isystem)
            ni=\$((i + 1))
            if (( ni <= \$# )); then
                next=\${!ni}
                case "\$next" in
                    /usr/${CROSS_PREFIX}/include|/usr/${CROSS_PREFIX}/include/*)
                        i=\$((i + 2))
                        continue
                        ;;
                esac
            fi
            ;;
    esac
    args+=("\$arg")
    i=\$((i + 1))
done
exec '$(escape_single "$real_compiler")' $stdinc \
    -isystem '$(escape_single "$overlay_gcc_dir/include")' \
    -isystem '$(escape_single "$overlay_gcc_dir/include-fixed")' \
    -isystem '$(escape_single "$msvcrt_overlay/include")' \
    -isystem '$(escape_single "/usr/${CROSS_PREFIX}/include")' \
    -B '$(escape_single "$overlay_gcc_dir")/' \
    -B '$(escape_single "$msvcrt_overlay/lib/")' \
    -L '$(escape_single "$overlay_gcc_dir")' \
    -L '$(escape_single "$msvcrt_overlay/lib")' \
    "\${args[@]}"
WRAPPER
        chmod +x "$toolchain_dir/${CROSS_PREFIX}-${compiler}"
    done
else
    for entry in "gcc:$real_cc" "g++:$real_cxx"; do
        compiler=${entry%%:*}
        real_compiler=${entry#*:}
        cat > "$toolchain_dir/${CROSS_PREFIX}-${compiler}" <<WRAPPER
#!/bin/sh
exec '$(escape_single "$real_compiler")' "\$@"
WRAPPER
        chmod +x "$toolchain_dir/${CROSS_PREFIX}-${compiler}"
    done
fi
CROSS_CC="$toolchain_dir/${CROSS_PREFIX}-gcc"
CROSS_CXX="$toolchain_dir/${CROSS_PREFIX}-g++"

effective_crt=$(probe_compiler_crt "$CROSS_CC")
if [[ $effective_crt != msvcrt ]]; then
    die "failed to configure an MSVCRT toolchain (effective CRT: $effective_crt)"
fi
printf 'Windows C runtime: MSVCRT (%s)\n' "$(if [[ -n $msvcrt_overlay ]]; then echo 'MSYS2 mingw64 overlay'; else echo 'native cross toolchain'; fi)"

# ---------------------------------------------------------------------------
# Qt 6 for Windows (official MSVCRT MinGW packages)
# ---------------------------------------------------------------------------
qt_override_prefix=
if [[ $qt_override != /nonexistent ]]; then
    for candidate in "$qt_override" "$qt_override/ucrt64" "$qt_override/mingw64"; do
        if [[ -f $candidate/bin/qmake.exe ]]; then
            qt_override_prefix=$candidate
            break
        fi
    done
    [[ -n $qt_override_prefix ]] || die "Qt prefix $qt_override does not contain bin/qmake.exe"
fi

if [[ -n $qt_override_prefix ]]; then
    qt_prefix=$qt_override_prefix
else
    qt_prefix="$prefix/qt"
    if [[ -d $prefix/qt/ucrt64 ]]; then
        rm -rf -- "$prefix/qt"
    fi
    if [[ ! -f $qt_prefix/bin/qmake.exe || ! -f $qt_prefix/bin/Qt6Qml.dll || ! -d $qt_prefix/qml/QtQuick || ${FORCE_REBUILD:-0} == 1 ]]; then
        mkdir -p "$prefix/downloads" "$qt_prefix"
        archives=(
            "qtbase-Windows-Windows_10_22H2-Mingw-Windows-Windows_10_22H2-X86_64.7z"
            "qtdeclarative-Windows-Windows_10_22H2-Mingw-Windows-Windows_10_22H2-X86_64.7z"
            "qttools-Windows-Windows_10_22H2-Mingw-Windows-Windows_10_22H2-X86_64.7z"
            "qtsvg-Windows-Windows_10_22H2-Mingw-Windows-Windows_10_22H2-X86_64.7z"
        )
        for archive in "${archives[@]}"; do
            path="$prefix/downloads/$archive"
            if [[ ! -s $path ]] || ! "$SEVENZIP" t "$path" >/dev/null 2>&1; then
                download_file "$QT_REPO_BASE/${QT_BUILD_TAG}${archive}" "$path"
            fi
            "$SEVENZIP" x -y -o"$qt_prefix" "$path" >/dev/null
        done
    fi
fi

[[ -f $qt_prefix/bin/qmake.exe && -f $qt_prefix/bin/Qt6Core.dll && -d $qt_prefix/lib ]] \
    || die "Qt Windows MinGW installation is incomplete: $qt_prefix"

qt_crt=$(detect_binary_crt "$qt_prefix/bin/Qt6Core.dll" || true)
if [[ -z $qt_crt ]]; then
    die "could not determine the C runtime used by Qt at $qt_prefix"
fi
if [[ $qt_crt != msvcrt ]]; then
    die "Qt at $qt_prefix uses the $qt_crt C runtime, but this project is built for MSVCRT; provide an MSVCRT Qt MinGW build (for example official Qt MinGW packages)"
fi

if [[ -f $qt_prefix/share/qt6/mkspecs/qconfig.pri ]]; then
    qt_mkspecs="$qt_prefix/share/qt6/mkspecs"
    qt_headers="$qt_prefix/include/qt6"
    qt_plugins="$qt_prefix/share/qt6/plugins"
    qt_qml="$qt_prefix/share/qt6/qml"
else
    qt_mkspecs="$qt_prefix/mkspecs"
    qt_headers="$qt_prefix/include"
    qt_plugins="$qt_prefix/plugins"
    qt_qml="$qt_prefix/qml"
fi
[[ -d $qt_headers/QtCore && -d $qt_plugins && -d $qt_qml ]] \
    || die "Qt layout is incomplete under $qt_prefix"
qt_version=$(sed -n 's/^QT_VERSION = //p' "$qt_mkspecs/qconfig.pri" 2>/dev/null | tr -d '\r' | head -n1)
qt_version=${qt_version:-$QT_VERSION}

# ---------------------------------------------------------------------------
# MSVCRT MinGW runtime DLLs for deployment
# ---------------------------------------------------------------------------
mkdir -p "$prefix/runtime"
runtime_source=
if [[ -n $msvcrt_overlay && -f $msvcrt_overlay/bin/libstdc++-6.dll \
    && -f $msvcrt_overlay/bin/libgcc_s_seh-1.dll && -f $msvcrt_overlay/bin/libwinpthread-1.dll ]]; then
    runtime_source=$msvcrt_overlay/bin
else
    local_bin="/usr/${CROSS_PREFIX}/bin"
    if [[ -f $local_bin/libstdc++-6.dll && -f $local_bin/libgcc_s_seh-1.dll && -f $local_bin/libwinpthread-1.dll ]]; then
        local_crt=$(detect_binary_crt "$local_bin/libstdc++-6.dll" || true)
        if [[ $local_crt == msvcrt ]]; then
            runtime_source=$local_bin
        fi
    fi
fi

if [[ -z $runtime_source ]]; then
    runtime_archive="MinGW-w64-x86_64-13.1.0-release-posix-seh-msvcrt-rt_v11-rev1-runtime.7z"
    runtime_path="$prefix/downloads/$runtime_archive"
    if [[ ! -s $runtime_path ]] || ! "$SEVENZIP" t "$runtime_path" >/dev/null 2>&1; then
        download_file "$QT_REPO_BASE/${QT_BUILD_TAG}${runtime_archive}" "$runtime_path"
    fi
    runtime_tmp=$(mktemp -d)
    trap 'rm -rf -- "$runtime_tmp"' EXIT
    "$SEVENZIP" x -y -o"$runtime_tmp" "$runtime_path" >/dev/null
    find "$runtime_tmp" -type f -name '*.dll' -exec cp -f {} "$prefix/runtime/" \;
    trap - EXIT
    rm -rf -- "$runtime_tmp"
    runtime_source=$prefix/runtime
fi

if [[ $runtime_source != "$prefix/runtime" ]]; then
    for dll in libgcc_s_seh-1.dll libstdc++-6.dll libwinpthread-1.dll; do
        [[ -f $runtime_source/$dll ]] || die "missing $dll in $runtime_source"
        cp -f "$runtime_source/$dll" "$prefix/runtime/$dll"
    done
fi
[[ -f $prefix/runtime/libstdc++-6.dll ]] || die "MinGW runtime DLLs are missing from $prefix/runtime"

# ---------------------------------------------------------------------------
# Qt host tools: use matching host tools when available, otherwise run the
# Windows moc/rcc/qmlcachegen/qmltyperegistrar with Wine. Qt's generated moc files check versions.
# ---------------------------------------------------------------------------
host_qmake=${HOST_QMAKE:-$(command -v qmake6 || command -v qmake || true)}
host_qt_version=
host_libexecs=
host_bins=
if [[ -n $host_qmake ]]; then
    host_qt_version=$("$host_qmake" -query QT_VERSION 2>/dev/null | tr -d '\r' || true)
    host_libexecs=$("$host_qmake" -query QT_HOST_LIBEXECS 2>/dev/null || true)
    host_bins=$("$host_qmake" -query QT_HOST_BINS 2>/dev/null || true)
fi
if [[ ${host_qt_version%%.*} == 6 && $host_qt_version == "$qt_version" && -x $host_libexecs/moc && -x $host_libexecs/rcc && -x $host_libexecs/qmlcachegen && -x $host_libexecs/qmltyperegistrar ]]; then
    qt_host_libexecs=$host_libexecs
    qt_host_bins=$host_bins
else
    wine_bin=$(command -v wine64 || command -v wine || true)
    [[ -n $wine_bin ]] || die "Wine is required to run the Qt $qt_version host tools (moc/rcc/qmlcachegen/qmltyperegistrar) when the host Qt version differs"
    tools_dir="$prefix/host-tools"
    mkdir -p "$tools_dir"
    user_home=${HOME:-$(getent passwd "$(id -u)" 2>/dev/null | cut -d: -f6 || true)}
    [[ -n $user_home ]] || user_home=/tmp
    for tool in moc rcc qmlcachegen qmltyperegistrar; do
        exe="$qt_prefix/bin/$tool.exe"
        [[ -f $exe ]] || die "missing Qt tool: $exe"
        cat > "$tools_dir/$tool" <<WRAPPER
#!/bin/sh
export PATH="/usr/bin:/bin\${PATH:+:\$PATH}"
export HOME="\${HOME:-$(escape_single "$user_home")}"
export WINEDEBUG="\${WINEDEBUG:--all}"
export WINEPATH="$(escape_single "$prefix/runtime")"
exec "$(escape_single "$wine_bin")" "$(escape_single "$exe")" "\$@"
WRAPPER
        chmod +x "$tools_dir/$tool"
    done
    qt_host_libexecs=$tools_dir
    qt_host_bins=$tools_dir
fi

# ---------------------------------------------------------------------------
# qmake wrapper answering the cross-target queries used by CXX-Qt/cc.
# ---------------------------------------------------------------------------
wrapper="$prefix/qmake-win.sh"
cat > "$wrapper" <<WRAPPER
#!/bin/sh
QT_PREFIX='$(escape_single "$qt_prefix")'
QT_VERSION_VALUE='$(escape_single "$qt_version")'
QT_HEADERS='$(escape_single "$qt_headers")'
QT_PLUGINS='$(escape_single "$qt_plugins")'
QT_QML='$(escape_single "$qt_qml")'
HOST_LIBEXECS='$(escape_single "$qt_host_libexecs")'
HOST_BINS='$(escape_single "$qt_host_bins")'
query="\$2"
case "\$query" in
    QT_VERSION) printf '%s\n' "\$QT_VERSION_VALUE" ;;
    QT_INSTALL_PREFIX|QT_INSTALL_ARCHDATA|QT_INSTALL_PREFIX/get|QT_INSTALL_ARCHDATA/get) printf '%s\n' "\$QT_PREFIX" ;;
    QT_INSTALL_HEADERS|QT_INSTALL_HEADERS/get) printf '%s\n' "\$QT_HEADERS" ;;
    QT_INSTALL_LIBS|QT_INSTALL_LIBS/get) printf '%s\n' "\$QT_PREFIX/lib" ;;
    QT_INSTALL_PLUGINS|QT_INSTALL_PLUGINS/get) printf '%s\n' "\$QT_PLUGINS" ;;
    QT_INSTALL_QML|QT_INSTALL_QML/get) printf '%s\n' "\$QT_QML" ;;
    QT_INSTALL_BINS|QT_INSTALL_BINS/get|QT_INSTALL_LIBEXECS|QT_INSTALL_LIBEXECS/get) printf '%s\n' "\$QT_PREFIX/bin" ;;
    QT_HOST_LIBEXECS|QT_HOST_LIBEXECS/get) printf '%s\n' "\$HOST_LIBEXECS" ;;
    QT_HOST_BINS|QT_HOST_BINS/get) printf '%s\n' "\$HOST_BINS" ;;
    QT_HOST_DATA|QT_HOST_DATA/get) printf '%s\n' "\$HOST_LIBEXECS/.." ;;
    *)
        if [ "\$1" = "-query" ] && [ -z "\$2" ]; then
            printf 'QT_VERSION:%s\nQT_INSTALL_PREFIX:%s\nQT_INSTALL_HEADERS:%s\nQT_INSTALL_LIBS:%s\nQT_INSTALL_PLUGINS:%s\nQT_INSTALL_QML:%s\nQT_HOST_LIBEXECS:%s\nQT_HOST_BINS:%s\n' \\
                "\$QT_VERSION_VALUE" "\$QT_PREFIX" "\$QT_HEADERS" "\$QT_PREFIX/lib" "\$QT_PLUGINS" "\$QT_QML" "\$HOST_LIBEXECS" "\$HOST_BINS"
            exit 0
        fi
        exit 1
        ;;
esac
WRAPPER
chmod +x "$wrapper"
printf 'prepared Windows x86_64 dependencies in %s\n' "$prefix"
printf '  Qt: %s (%s, %s CRT)\n' "$qt_prefix" "$qt_version" "$qt_crt"
