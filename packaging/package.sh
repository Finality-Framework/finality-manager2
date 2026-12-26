#!/usr/bin/env bash
set -euo pipefail

project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
root=$(dirname -- "$project")
version=$(cat "$root/VERSION" 2>/dev/null || sed -n 's/^version = "\(.*\)"/\1/p' "$project/Cargo.toml" | head -n 1)
output=$(realpath -m -- "${PACKAGE_OUTPUT:-$project/dist}")
export PACKAGE_JOBS=${PACKAGE_JOBS:-$(getconf _NPROCESSORS_ONLN)}
loader=$(realpath -- "${LOADER_JAR:-$project/res/finality-loader-$version.jar}")
format=${1:-}

case "$format" in
    deb|arch|appimage|flatpak) ;;
    *) echo "Usage: $0 {deb|arch|appimage|flatpak}" >&2; exit 2 ;;
esac
mkdir -p -- "$output"

case "$format" in
    deb)
        DIST_DIR="$output" LOADER_JAR="$loader" \
            QMAKE="${QMAKE:-$(command -v qmake6 || command -v qmake)}" \
            "$project/packaging/package-deb.sh"
        ;;
    appimage)
        work=$(mktemp -d)
        trap 'rm -rf -- "$work"' EXIT
        MAKE="${MAKE:-make}" QMAKE="${QMAKE:-$(command -v qmake6 || command -v qmake)}" \
            LOADER_JAR="$loader" "$project/packaging/package-appimage.sh" \
            "$work/build" "$output/finality-manager-qt-$version-$(uname -m).AppImage"
        ;;
    flatpak)
        make -C "$project" flatpak DIST_DIR="$output"
        ;;
    arch)
        work=$(mktemp -d)
        trap 'rm -rf -- "$work"' EXIT
        mkdir -p "$work/source/finality-manager-qt/res" "$work/source/finality-manager2"
        cp "$root/VERSION" "$work/source/"
        cp -R "$project"/{Cargo.toml,Cargo.lock,build.rs,Makefile,README.md,src,qml,packaging,.cargo} \
            "$work/source/finality-manager-qt/"
        cp -R "$project"/res/{en.properties,zh-CN.properties,zh-TW.properties,aoh2de.png,aoh3.png,logo.png,default-background.jpg,noise.png,icons} \
            "$work/source/finality-manager-qt/res/"
        cp "$loader" "$work/source/finality-manager-qt/res/finality-loader-$version.jar"
        cp -R "$root/finality-manager2"/{LICENSE,src} "$work/source/finality-manager2/"
        rm -f "$work/source/finality-manager-qt/packaging/PKGBUILD.orig"
        tar -czf "$work/finality-source.tar.gz" -C "$work/source" .
        read -r checksum _ < <(sha256sum "$work/finality-source.tar.gz")
        sed -e "s/@VERSION@/$version/" -e "s/@SOURCE_SHA256@/$checksum/" \
            "$project/packaging/PKGBUILD" > "$work/PKGBUILD"
        (cd "$work" && PKGDEST="$output" makepkg --noconfirm --force)
        ;;
esac
