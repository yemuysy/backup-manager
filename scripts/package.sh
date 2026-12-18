#!/usr/bin/env bash
# Build on the actual target OS. No cross-platform path translation in the app.
set -euo pipefail
cd "$(dirname "$0")/.."
tag=${1:-preview-local}
[[ $tag =~ ^(v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9][a-zA-Z0-9.-]*)?|preview-[a-zA-Z0-9-]+)$ ]] || exit 2
version=$(awk -F'"' '/^version/ {print $2;exit}' Cargo.toml)
if [[ $tag == v* && ${tag%%-*} != v"$version" ]];then echo 'Package version does not match tag' >&2;exit 2;fi
if [[ -e release ]];then echo 'Move the previous release/ first' >&2;exit 2;fi
case "$(uname -s)" in Linux) os=linux;; Darwin) os=darwin;; MINGW*|MSYS*) os=windows;; *) exit 2;;esac
case "$(uname -m)" in x86_64|amd64) arch=amd64;; arm64|aarch64) arch=arm64;; *) exit 2;;esac
ext=''
if [[ $os == windows ]];then ext=.exe;fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
out="$PWD/release"
app="$tmp/BackupManager"
bin="$app/bin"
mkdir -p "$out" "$bin" "$tmp/sender"
sha() {
  if command -v sha256sum >/dev/null;then sha256sum "$@";else shasum -a 256 "$@";fi
}
fetch(){
  local file="restic_0.20.0_$1"
  if [[ -n "${RESTIC_CACHE:-}" ]];then
    cp "$RESTIC_CACHE/$file" "$tmp/$file"
  else
    curl --proto '=https' --proto-redir '=https' --retry 4 -fsSL "https://github.com/restic/restic/releases/download/v0.20.0/$file" -o "$tmp/$file"
  fi
  echo "$2  $tmp/$file" | sha -c -
  if [[ $os == windows ]];then
    if [[ $file == *.zip ]];then
      7z x -so "$tmp/$file" '*.exe' > "$bin/$3"
    else
      7z x -so "$tmp/$file" > "$bin/$3"
    fi
  else
    bzip2 -dc "$tmp/$file" > "$bin/$3"
  fi
  chmod +x "$bin/$3"
}
case "$os-$arch" in
 windows-amd64)
   fetch windows_amd64.zip bba9061c3dce081701ab353ec8cb73a78be73b71a538aad560f2d1067602b7fe restic.exe
   fetch linux_amd64.bz2 0ccd9fa7885074a24603b051e01bf9bd8b5e45d6a1791e9d9887e9e9372107f7 restic-linux
   cp engine.sh "$bin/";;
 darwin-arm64) fetch darwin_arm64.bz2 0962c515acd9fb6937a658e9d8505200f72a6a0c6a2d334c0290b8002377dfb7 restic;;
 darwin-amd64) fetch darwin_amd64.bz2 21f0070ef2bc6f3da2e33c070628e3e026e5237ba5fcddb1f9e0e8cabdd809d5 restic;;
 linux-amd64) fetch linux_amd64.bz2 0ccd9fa7885074a24603b051e01bf9bd8b5e45d6a1791e9d9887e9e9372107f7 restic;;
 linux-arm64) fetch linux_arm64.bz2 1188daded239bccb5952a01d2ad33e77a0d3dc34f9d9fc1e7fdda618d44938ef restic;;
 *) exit 2;;
esac
"$bin/restic$ext" version
cp scripts/RESTIC-LICENSE.txt "$bin/"
cp README*.md "$app/"
cp -r docs "$app/"
if [[ $os == windows ]];then
  nsis="/c/Program Files (x86)/NSIS/makensis.exe"
  installer="$out/BackupManager-$tag-Setup-x64.exe"
  make_installer() {
    local source=$1 output=$2
    MSYS2_ARG_CONV_EXCL="*" "$nsis" -V2 -INPUTCHARSET UTF8 "-DTAG=$tag" "-DSOURCE=$(cygpath -w "$source")" "-DOUTPUT=$(cygpath -w "$output")" "$(cygpath -w "$PWD/scripts/windows.nsi")"
    test -s "$output"
  }
  # Check native NSIS paths and recursive includes before compiling Rust.
  make_installer "$app" "$tmp/installer-check.exe"
fi
node --check ui/main.js
node scripts/test-languages.cjs
bash -n engine.sh
cargo test --workspace --locked --release
cargo build --workspace --locked --release --features qa
build="${CARGO_TARGET_DIR:-target}/release"
cp "$build/backup-transfer$ext" "$bin/"
qa="$tmp/tests"
mkdir -p "$qa"
cp -r "$bin" "$qa/"
cp "$build/backup-manager$ext" "$qa/"
if [[ -f $build/WebView2Loader.dll ]];then cp "$build/WebView2Loader.dll" "$qa/";cp "$build/WebView2Loader.dll" "$app/";fi
"$qa/backup-manager$ext" --test-local || { cat "$qa/test-local.txt";exit 1; }
grep -F 'Ok(())' "$qa/test-local.txt"
if [[ $os == linux ]];then
  timeout 80 xvfb-run -a "$qa/backup-manager" --ui-test
  node -e 'let r=require(process.argv[1]); if(r.exception||r.languages?.join(',')!=='en,zh-CN'||r.tiles!==3||!r.compose||!r.sftp||r.overflow) throw Error(JSON.stringify(r)); console.log(r)' "$qa/ui-result.json"
fi
cargo build --workspace --locked --release
cp "$build/backup-transfer$ext" "$tmp/sender/backup-transfer-$os-$arch$ext"
cp docs/network*.md "$tmp/sender/"
if [[ $os == windows ]];then
  cp "$build/backup-manager.exe" "$app/BackupManager.exe"
  make_installer "$app" "$installer"
  (cd "$tmp" && 7z a -tzip "$out/BackupManager-$tag-windows-x64.zip" BackupManager)
  (cd "$tmp/sender" && 7z a -tzip "$out/backup-transfer-windows-amd64-$tag.zip" ./*)
else
  tar -czf "$out/backup-transfer-$os-$arch-$tag.tar.gz" -C "$tmp/sender" .
  if [[ $os == darwin ]];then
    image="$tmp/disk"
    contents="$image/Backup Manager.app/Contents"
    mkdir -p "$contents/MacOS" "$contents/Resources"
    cp "$build/backup-manager" "$contents/MacOS/"
    cp -R "$bin" "$contents/Resources/"
    cp -R "$app/docs" "$contents/Resources/"
    cp README*.md "$image/"
    sed "s/@VERSION@/$version/g" scripts/Info.plist > "$contents/Info.plist"
    plutil -lint "$contents/Info.plist"
    mkdir "$tmp/icon.iconset"
    for size in 16 32 128 256 512;do
      sips -z $size $size icons/icon.png --out "$tmp/icon.iconset/icon_${size}x${size}.png" >/dev/null
      sips -z $((size*2)) $((size*2)) icons/icon.png --out "$tmp/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
    done
    iconutil -c icns "$tmp/icon.iconset" -o "$contents/Resources/BackupManager.icns"
    for f in "$contents/Resources/bin/restic" "$contents/Resources/bin/backup-transfer" "$image/Backup Manager.app";do codesign --force --sign - "$f";done
    codesign --verify --deep --strict "$image/Backup Manager.app"
    ln -s /Applications "$image/Applications"
    # macOS may hold the temporary disk image open while indexing it.
    # Only copy a successfully verified image into the release directory.
    for attempt in 1 2 3 4 5; do
      dmg="$tmp/attempt-$attempt.dmg"
      if hdiutil create -fs HFS+ -volname "Backup Manager" -srcfolder "$image" -format UDZO "$dmg" && hdiutil verify "$dmg"; then
        cp "$dmg" "$out/BackupManager-$tag-macOS-$arch.dmg"
        break
      fi
      if [[ $attempt == 5 ]]; then echo 'Failed to create a verified disk image' >&2; exit 1; fi
      sleep "$((attempt * 5))"
    done
  else
    cp "$build/backup-manager" "$app/backup-manager"
    chmod +x "$app/backup-manager" "$bin/restic" "$bin/backup-transfer"
    tar -czf "$out/BackupManager-$tag-linux-$arch.tar.gz" -C "$tmp" BackupManager
    deb="$tmp/deb"
    mkdir -p "$deb/opt" "$deb/usr/share/applications" "$deb/usr/share/pixmaps" "$deb/DEBIAN"
    cp -r "$app" "$deb/opt/"
    cp icons/icon.png "$deb/usr/share/pixmaps/backup-manager.png"
    cp scripts/backup-manager.desktop "$deb/usr/share/applications/"
    printf 'Package: yemu-backup-manager\nVersion: %s\nArchitecture: %s\nMaintainer: Backup Manager Project <backup-manager@localhost>\nDepends: libwebkit2gtk-4.1-0, libgtk-3-0, xdg-utils\nDescription: Desktop backup and restore with Restic and SFTP\n' "$version" "$arch" > "$deb/DEBIAN/control"
    dpkg-deb --build --root-owner-group "$deb" "$out/BackupManager-$tag-linux-$arch.deb"
  fi
fi
(cd "$out";sha * > "checksums-$os-$arch.txt")
