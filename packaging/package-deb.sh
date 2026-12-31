#!/usr/bin/env bash
set -euo pipefail

project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
root=$(dirname -- "$project")
version=$(cat "$root/VERSION" 2>/dev/null || sed -n 's/^version = "\(.*\)"/\1/p' "$project/Cargo.toml" | head -n 1)
output=$(realpath -m -- "${DIST_DIR:-$project/dist}")
jobs=${PACKAGE_JOBS:-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 2)}
loader=$(realpath -- "${LOADER_JAR:-$project/res/finality-loader-$version.jar}")

case "$(uname -m)" in
    x86_64|amd64) arch=amd64 ;;
    aarch64|arm64) arch=arm64 ;;
    *) arch=$(uname -m) ;;
esac

mkdir -p -- "$output"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
stage="$work/stage"
control_dir="$work/control"
mkdir -p "$stage" "$control_dir"

make_args=(-C "$project" -j"$jobs" BUILD_DIR="$work/build" VERSION="$version"
    LOADER_JAR="$loader" DESTDIR="$stage" PREFIX=/usr)
if [[ -n ${QMAKE:-} ]]; then make_args+=(QMAKE="$QMAKE"); fi
make "${make_args[@]}" install

installed_size=$(du -sk "$stage/usr" | cut -f1)
cat > "$control_dir/control" <<CONTROL
Package: finality-manager-qt
Version: $version
Section: games
Priority: optional
Architecture: $arch
Installed-Size: $installed_size
Maintainer: Finality Team
Homepage: https://github.com/Finality-Framework
Depends: libc6, libstdc++6, libgcc-s1, qt6-qpa-plugins, libqt6network6, qml6-module-qml, qml6-module-qtqml, qml6-module-qtqml-models, qml6-module-qtqml-workerscript, qml6-module-qtquick, qml6-module-qtquick-controls, qml6-module-qtquick-dialogs, qml6-module-qtquick-layouts, qml6-module-qtquick-templates, qml6-module-qtquick-window, qml6-module-qtquick-shapes, qml6-module-qtquick-effects, qml6-module-qt-labs-folderlistmodel
Recommends: qt6-wayland, qt6-translations-l10n
Description: Manager for Finality game instances and mods
 Finality Manager Qt manages Age of History II Definitive Edition and Age of History 3
 instances, playlists and mods. The application is built with Rust, CXX-Qt and
 Qt Quick, using FluentWinUI3 on Windows and the Basic Qt Quick style on Linux.
CONTROL

(
    cd "$stage"
    find . -type f -print0 | sort -z | while IFS= read -r -d '' file; do
        printf '%s  %s\n' "$(md5sum "$file" | cut -d' ' -f1)" "${file#./}"
    done > "$control_dir/md5sums"
)

printf '2.0\n' > "$work/debian-binary"
tar --owner=0 --group=0 --numeric-owner -C "$control_dir" -czf "$work/control.tar.gz" .
tar --owner=0 --group=0 --numeric-owner -C "$stage" -czf "$work/data.tar.gz" .

deb="$output/finality-manager-qt_${version}_${arch}.deb"
rm -f -- "$deb"
(
    cd "$work"
    ar rc "$deb" debian-binary control.tar.gz data.tar.gz
)
printf 'Built %s\n' "$deb"
