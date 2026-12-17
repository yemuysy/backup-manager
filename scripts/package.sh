#!/usr/bin/env bash
# Run from a Linux x64 checkout. Outputs are written only after a successful build.
set -euo pipefail
cd "$(dirname "$0")/.."
tag=${1:-preview-local}
if [[ ! $tag =~ ^(v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9][a-zA-Z0-9.-]*)?|preview-[a-zA-Z0-9-]+)$ ]]; then
  echo 'Expected vX.Y.Z, vX.Y.Z-suffix or preview-name' >&2
  exit 2
fi
if [[ -e release ]]; then echo 'Move the previous release/ before building again' >&2; exit 2; fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
app="$tmp/BackupManager"
out="$tmp/packages"
mkdir -p "$app/bin" "$app/Senders" "$out"
restic=0.20.0
fetch() {
  local file="restic_${restic}_$1"
  if [[ -n "${RESTIC_CACHE:-}" ]]; then
    cp "$RESTIC_CACHE/$file" "$tmp/$file"
  else
    curl --proto '=https' --proto-redir '=https' --retry 3 -fsSL "https://github.com/restic/restic/releases/download/v$restic/$file" -o "$tmp/$file"
  fi
  echo "$2  $tmp/$file" | sha256sum -c -
}
fetch linux_amd64.bz2 0ccd9fa7885074a24603b051e01bf9bd8b5e45d6a1791e9d9887e9e9372107f7
fetch windows_amd64.zip bba9061c3dce081701ab353ec8cb73a78be73b71a538aad560f2d1067602b7fe
bzip2 -dc "$tmp/restic_${restic}_linux_amd64.bz2" > "$app/bin/restic-linux"
unzip -p "$tmp/restic_${restic}_windows_amd64.zip" '*.exe' > "$app/bin/restic.exe"
chmod 755 "$app/bin/restic-linux"
echo "c109579d3a1a4d26094bef5400ac5645fceb1043414c05f51b8fb48272001c72  $app/bin/restic-linux" | sha256sum -c -
echo "2683eb2b061f11568b9132ac0242f183ba4b3a0ed7630f1186a57e889c82a0e2  $app/bin/restic.exe" | sha256sum -c -
cp scripts/RESTIC-LICENSE.txt engine.sh "$app/bin/"
cp README.md 局域网备份指南.md 备份任务配置示例.md 备份管理器使用与恢复说明.md "$app/"
cp transfer/NOTICES.txt 局域网备份指南.md "$app/Senders/"

(
  cd transfer
  go mod verify
  go vet ./...
  for osarch in linux/amd64 linux/arm64 darwin/amd64 darwin/arm64 windows/amd64; do
    os=${osarch%/*}
    arch=${osarch#*/}
    name="backup-transfer-$os-$arch"
    file=$name
    if [[ $os == windows ]]; then file+=.exe; fi
    CGO_ENABLED=0 GOOS=$os GOARCH=$arch go build -mod=readonly -trimpath -ldflags='-s -w' -o "$app/Senders/$file" .
    chmod +x "$app/Senders/$file"
    if [[ $os == windows ]]; then
      cp "$app/Senders/$file" "$app/bin/backup-transfer.exe"
      (cd "$app/Senders" && zip -q "$out/$name-$tag.zip" "$file" NOTICES.txt 局域网备份指南.md)
    else
      tar -czf "$out/$name-$tag.tar.gz" -C "$app/Senders" "$file" NOTICES.txt 局域网备份指南.md
    fi
  done
  TEST_EXE="$app/Senders/backup-transfer-linux-amd64" TEST_RESTIC="$app/bin/restic-linux" go test -mod=readonly -count=1 -timeout 120s ./...
)
(cd "$app/Senders" && sha256sum backup-transfer-* > SHA256SUMS.txt)
bash -n engine.sh
node --check ui/main.js
cargo build --locked --release --target x86_64-pc-windows-gnu
target="${CARGO_TARGET_DIR:-target}/x86_64-pc-windows-gnu/release"
cp "$target/backup-manager.exe" "$app/BackupManager.exe"
cp "$target/WebView2Loader.dll" "$app/"
makensis -V2 "-DTAG=$tag" "-DSOURCE=$app" "-DOUTPUT=$out/BackupManager-$tag-Setup-x64.exe" scripts/windows.nsi
test -s "$out/BackupManager-$tag-Setup-x64.exe"
(cd "$tmp" && zip -qr "$out/BackupManager-$tag-windows-x64.zip" BackupManager)
(
  cd "$out"
  for f in *.zip; do unzip -tq "$f"; done
  for f in *.tar.gz; do tar -tzf "$f" >/dev/null; done
  sha256sum *.exe *.zip *.tar.gz > SHA256SUMS.txt
  sha256sum -c SHA256SUMS.txt
)
mkdir release
cp "$out/"* release/
