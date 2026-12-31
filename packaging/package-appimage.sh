#!/usr/bin/env bash
set -euo pipefail

if (( $# != 2 )); then
    printf 'Usage: %s BUILD_DIR OUTPUT.AppImage\n' "$0" >&2
    exit 2
fi

metadata=$(cd -- "$(dirname -- "$0")" && pwd)
project=$(cd -- "$metadata/.." && pwd)
build_dir=$(realpath -m -- "$1")
output=$(realpath -m -- "$2")
mkdir -p -- "$(dirname -- "$output")"
appdir=$(mktemp -d)
output_stage=$(mktemp -d "$(dirname -- "$output")/.appimage.XXXXXX")
cleanup() {
    rm -rf -- "$appdir" "$output_stage"
}
trap cleanup EXIT
app_id=io.github.finalityframework.FinalityManager
version=$(cat "$project/../VERSION" 2>/dev/null || sed -n 's/^version = "\(.*\)"/\1/p' "$project/Cargo.toml" | head -n 1)

qmake=${QMAKE:-qmake6}
if ! command -v "$qmake" >/dev/null 2>&1; then qmake=qmake; fi

make_args=(-C "$project" BUILD_DIR="$build_dir" VERSION="$version" QMAKE="$qmake")
if [[ -n ${LOADER_JAR:-} ]]; then
    make_args+=(LOADER_JAR="$(realpath -- "$LOADER_JAR")")
fi
"${MAKE:-make}" "${make_args[@]}"
"${MAKE:-make}" "${make_args[@]}" DESTDIR="$appdir" PREFIX=/usr install

install -m755 "$metadata/AppRun" "$appdir/AppRun"
install -m644 "$metadata/$app_id.desktop" "$appdir/$app_id.desktop"
install -m644 "$metadata/$app_id.png" "$appdir/$app_id.png"
ln -s "$app_id.png" "$appdir/.DirIcon"

if [[ -n ${QT_PLUGINS_DIR:-} ]]; then
    plugin_dir=$QT_PLUGINS_DIR
else
    plugin_dir=$("$qmake" -query QT_INSTALL_PLUGINS)
fi
if [[ ! -d $plugin_dir/platforms ]]; then
    printf 'Qt 6 plugins not found. Set QT_PLUGINS_DIR to the build Qt installation.\n' >&2
    exit 1
fi

plugin_target="$appdir/usr/plugins"
mkdir -p "$plugin_target" "$appdir/usr/lib" "$appdir/usr/translations"
install -Dm644 /dev/stdin "$appdir/usr/bin/qt.conf" <<'INI'
[Paths]
Prefix=..
Plugins=plugins
QmlImports=qml
Translations=translations
INI
for group in iconengines imageformats platforminputcontexts tls xcbglintegrations wayland-decoration-client \
             wayland-graphics-integration-client wayland-shell-integration styles platformthemes; do
    if [[ -d $plugin_dir/$group ]]; then cp -aL "$plugin_dir/$group" "$plugin_target/"; fi
done
mkdir -p "$plugin_target/platforms"
for plugin in libqxcb.so libqwayland.so libqwayland-egl.so libqoffscreen.so libqminimal.so; do
    if [[ -f $plugin_dir/platforms/$plugin ]]; then
        cp -L "$plugin_dir/platforms/$plugin" "$plugin_target/platforms/"
    fi
done

if [[ -n ${QT_QML_DIR:-} ]]; then
    qml_source=$QT_QML_DIR
else
    qml_source=$("$qmake" -query QT_INSTALL_QML)
fi
qml_target="$appdir/usr/qml"
for module in QtCore QtQml QtQuick Qt/labs/settings; do
    if [[ -d $qml_source/$module ]]; then
        mkdir -p "$qml_target/$(dirname -- "$module")"
        cp -aL "$qml_source/$module" "$qml_target/$module"
    fi
done

if [[ -n ${QT_PLUGINS_DIR:-} ]]; then
    translations=$(dirname -- "$plugin_dir")/translations
else
    translations=$("$qmake" -query QT_INSTALL_TRANSLATIONS)
fi
for locale in en zh_CN zh_TW; do
    catalog="$translations/qtbase_$locale.qm"
    if [[ -f $catalog ]]; then cp "$catalog" "$appdir/usr/translations/"; fi
done

# Collect the runtime libraries needed by the executable, plugins and QML modules.
while IFS= read -r -d '' binary; do
    dependencies=$(ldd "$binary")
    if [[ $dependencies == *"=> not found"* ]]; then
        if [[ $binary == "$plugin_target/"* && $binary != "$plugin_target/platforms/"* ]]; then
            printf 'Skipping optional Qt plugin with missing dependencies: %s\n' "${binary#"$plugin_target/"}" >&2
            rm -- "$binary"
            continue
        fi
        printf 'Missing dependencies for %s:\n%s\n' "$binary" "$dependencies" >&2
        exit 1
    fi
    while read -r soname path; do
        case "$soname" in
            /*|ld-linux*.so.*|libc.so.*|libm.so.*|libpthread.so.*|libdl.so.*|librt.so.*|libresolv.so.*|libutil.so.*|\
            libanl.so.*|libmvec.so.*|libGL.so.*|libGLX.so.*|libGLdispatch.so.*|libEGL.so.*|\
            libOpenGL.so.*|libGLES*.so.*|libvulkan.so.*|libdrm.so.*|libgbm.so.*) continue ;;
        esac
        target="$appdir/usr/lib/$soname"
        if [[ ! -f $target ]]; then cp -L "$path" "$target"; fi
    done < <(awk '$2 == "=>" && $3 ~ /^\// {print $1, $3}' <<< "$dependencies")
done < <(find "$appdir/usr/bin" "$plugin_target" "$qml_target" -type f \
    \( -name finality-manager-qt -o -name '*.so' \) -print0 2>/dev/null)

export APPIMAGE_EXTRACT_AND_RUN=1
runtime=()
if [[ -n ${APPIMAGE_RUNTIME:-} ]]; then runtime=(--runtime-file "$APPIMAGE_RUNTIME"); fi
"${APPIMAGETOOL:-appimagetool}" --no-appstream "${runtime[@]}" "$appdir" \
    "$output_stage/$(basename -- "$output")"
mv -f -- "$output_stage/$(basename -- "$output")" "$output"
