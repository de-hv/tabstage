#!/bin/sh
# Installs Tabstage from its GitHub releases.
#
#   curl -fsSL https://de-hv.github.io/tabstage/install.sh | sh
#   curl -fsSL https://de-hv.github.io/tabstage/install.sh | sh -s -- --appimage
#
# macOS: with Homebrew installs the cask de-hv/tap/tabstage, otherwise copies
# Tabstage.app from the .dmg to /Applications (or ~/Applications).
# Linux: installs the native package for your distribution: .deb with apt,
# .rpm with dnf or zypper, and on Arch-based systems the AUR package
# tabstage-bin (paru or yay) or the release .pkg.tar.zst with pacman. Without
# sudo or on other distributions it installs the AppImage for your user.
#
# Every download is checked against the SHA256SUMS file of the release.
# The method used is remembered so --uninstall can remove it the same way.

set -eu

REPO="${TABSTAGE_REPO:-de-hv/tabstage}"
APP_NAME="Tabstage"

say() { printf '%s\n' "$*"; }
fail() {
  printf 'tabstage install: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<'USAGE'
Usage: install.sh [options]

  --version vX.Y.Z  Install that release instead of the latest
  --appimage        Linux: install the AppImage for your user, not a package
  --no-brew         macOS: install the .dmg even if Homebrew is available
  --system          Accepted for compatibility, native packages are the default
  --uninstall       Remove Tabstage the way this script installed it
  --dry-run         Show what would be installed and the commands, change nothing
  -h, --help        Show this help
USAGE
}

# --- Pure helpers (tested in tests/install_test.sh) ------------------------

normalize_os() {
  case $1 in
    Darwin) echo macos ;;
    Linux) echo linux ;;
    *) echo "$1" ;;
  esac
}

normalize_arch() {
  case $1 in
    x86_64 | amd64) echo x86_64 ;;
    arm64 | aarch64) echo aarch64 ;;
    *) echo "$1" ;;
  esac
}

# Download URLs listed in a GitHub release JSON read from stdin.
asset_urls() {
  grep -o '"browser_download_url": *"[^"]*"' | sed 's/.*"\(https[^"]*\)"$/\1/'
}

# Tag of a GitHub release JSON read from stdin.
release_tag() {
  grep -o '"tag_name": *"[^"]*"' | head -n 1 | sed 's/.*"\([^"]*\)"$/\1/'
}

# pick_asset OS ARCH KIND URLS -> the URL to download, or nothing.
# KIND is app (dmg or AppImage), deb, rpm or pkg (Arch).
pick_asset() {
  os=$1 arch=$2 kind=$3 urls=$4
  case "$os/$kind/$arch" in
    macos/app/*) pattern='_universal\.dmg$' ;;
    linux/app/x86_64) pattern='_amd64\.AppImage$' ;;
    linux/app/aarch64) pattern='_aarch64\.AppImage$' ;;
    linux/deb/x86_64) pattern='_amd64\.deb$' ;;
    linux/deb/aarch64) pattern='_arm64\.deb$' ;;
    linux/rpm/x86_64) pattern='\.x86_64\.rpm$' ;;
    linux/rpm/aarch64) pattern='\.aarch64\.rpm$' ;;
    linux/pkg/x86_64) pattern='-x86_64\.pkg\.tar\.zst$' ;;
    *) return 0 ;;
  esac
  printf '%s\n' "$urls" | grep -E -e "$pattern" | head -n 1 || true
}

# expected_sum FILE SUMS -> the SHA-256 listed for FILE in a SHA256SUMS text.
expected_sum() {
  printf '%s\n' "$2" | awk -v file="$1" '$2 == file || $2 == "*" file { print $1; exit }'
}

# distro_family OS_RELEASE_FILE -> debian, fedora, suse, arch or unknown.
distro_family() {
  ids=$(sed -n -e 's/^ID=//p' -e 's/^ID_LIKE=//p' "$1" 2>/dev/null | tr -d "\"'" | tr '\n' ' ')
  for id in $ids; do
    case $id in
      debian | ubuntu) echo debian; return 0 ;;
      fedora | rhel | centos) echo fedora; return 0 ;;
      suse | opensuse*) echo suse; return 0 ;;
      arch | archlinux) echo arch; return 0 ;;
    esac
  done
  echo unknown
}

has_word() {
  case " $1 " in
    *" $2 "*) return 0 ;;
    *) return 1 ;;
  esac
}

# choose_method OS FAMILY ARCH FLAGS TOOLS -> brew, dmg, apt, dnf, zypper,
# aur, pacman or appimage. FLAGS and TOOLS are space separated words: the
# flags appimage, no-brew and pinned (a --version was given), and the tools
# found among sudo, brew, paru and yay.
choose_method() {
  os=$1 family=$2 arch=$3 flags=$4 tools=$5
  case $os in
    macos)
      if has_word "$tools" brew && ! has_word "$flags" no-brew && ! has_word "$flags" pinned; then
        echo brew
      else
        echo dmg
      fi
      ;;
    linux)
      if has_word "$flags" appimage || ! has_word "$tools" sudo; then
        echo appimage
        return 0
      fi
      case $family in
        debian) echo apt ;;
        fedora) echo dnf ;;
        suse) echo zypper ;;
        arch)
          if [ "$arch" != x86_64 ]; then
            echo appimage
          elif ! has_word "$flags" pinned && { has_word "$tools" paru || has_word "$tools" yay; }; then
            echo aur
          else
            echo pacman
          fi
          ;;
        *) echo appimage ;;
      esac
      ;;
  esac
}

# method_kind METHOD -> the release asset kind it needs, or none.
method_kind() {
  case $1 in
    apt) echo deb ;;
    dnf | zypper) echo rpm ;;
    pacman) echo pkg ;;
    dmg | appimage) echo app ;;
    *) echo none ;;
  esac
}

method_label() {
  case $1 in
    brew) echo "Homebrew cask de-hv/tap/tabstage" ;;
    dmg) echo "the .dmg, copied to the Applications folder" ;;
    apt) echo "the .deb package, with apt" ;;
    dnf) echo "the .rpm package, with dnf" ;;
    zypper) echo "the .rpm package, with zypper" ;;
    aur) echo "the AUR package tabstage-bin" ;;
    pacman) echo "the .pkg.tar.zst package, with pacman" ;;
    appimage) echo "the AppImage, for your user" ;;
  esac
}

# aur_has_package -> success when tabstage-bin is published in the AUR.
aur_has_package() {
  case ${TABSTAGE_AUR:-} in
    yes) return 0 ;;
    no) return 1 ;;
  esac
  command -v curl >/dev/null 2>&1 || return 1
  curl -fsS "https://aur.archlinux.org/rpc/v5/info?arg%5B%5D=tabstage-bin" 2>/dev/null | grep -q '"resultcount": *[1-9]'
}

# --- Side effects ----------------------------------------------------------

need() {
  command -v "$1" >/dev/null 2>&1 || fail "this needs '$1', please install it and try again"
}

fetch_release() {
  if [ -n "${TABSTAGE_RELEASE_JSON:-}" ]; then
    cat "$TABSTAGE_RELEASE_JSON"
  elif [ -n "$version" ]; then
    curl -fsSL "https://api.github.com/repos/$REPO/releases/tags/$version"
  else
    curl -fsSL "https://api.github.com/repos/$REPO/releases/latest"
  fi
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{ print $1 }'
  else
    shasum -a 256 "$1" | awk '{ print $1 }'
  fi
}

# download URL DIR SUMS_URL -> path of the verified file
download() {
  url=$1 dir=$2 sums_url=$3
  file="$dir/${url##*/}"
  say "Downloading ${url##*/}…" >&2
  curl -fL --progress-bar -o "$file" "$url"
  [ -n "$sums_url" ] || fail "the release has no SHA256SUMS file, refusing to install an unverified download"
  sums=$(curl -fsSL "$sums_url")
  expected=$(expected_sum "${url##*/}" "$sums")
  [ -n "$expected" ] || fail "SHA256SUMS does not list ${url##*/}"
  actual=$(sha256_of "$file")
  [ "$expected" = "$actual" ] || fail "checksum mismatch for ${url##*/}, the download may be corrupted"
  printf '%s\n' "$file"
}

install_macos() {
  file=$1 dir=$2
  need hdiutil
  mount="$dir/mount"
  mkdir -p "$mount"
  hdiutil attach -nobrowse -quiet -readonly -mountpoint "$mount" "$file"
  target=/Applications
  [ -w "$target" ] || target="$HOME/Applications"
  mkdir -p "$target"
  rm -rf "$target/$APP_NAME.app"
  # Files downloaded by curl carry no quarantine flag, so Gatekeeper does
  # not block the app even before it is notarized.
  ditto "$mount/$APP_NAME.app" "$target/$APP_NAME.app"
  hdiutil detach -quiet "$mount"
  say "Installed $target/$APP_NAME.app"
}

install_appimage() {
  file=$1 tag=$2
  bin="$HOME/.local/bin"
  apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
  icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/128x128/apps"
  mkdir -p "$bin" "$apps" "$icons"
  install -m 755 "$file" "$bin/tabstage"
  curl -fsSL -o "$icons/tabstage.png" \
    "https://raw.githubusercontent.com/$REPO/$tag/src-tauri/icons/128x128.png" || true
  cat >"$apps/tabstage.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=$APP_NAME
Comment=Tickets, statuses and notes that open in the browser you choose
Exec=$bin/tabstage
Icon=tabstage
Categories=Utility;Network;
Terminal=false
DESKTOP
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$apps" || true
  fi
  say "Installed $bin/tabstage"
  case ":$PATH:" in
    *":$bin:"*) ;;
    *) say "Add $bin to your PATH to run 'tabstage' from a terminal." ;;
  esac
  say "AppImages need FUSE 2; if it does not start, install libfuse2 (or fuse-libs)."
}

run() {
  if [ "$dry_run" -eq 1 ]; then
    say "  $*"
  else
    "$@"
  fi
}

as_root() {
  if [ "$(id -u)" -eq 0 ]; then
    run "$@"
  else
    run sudo "$@"
  fi
}

available_tools() {
  found=""
  for tool in sudo brew paru yay; do
    command -v "$tool" >/dev/null 2>&1 || continue
    # AUR helpers refuse to run as root.
    if [ "$(id -u)" -eq 0 ] && { [ "$tool" = paru ] || [ "$tool" = yay ]; }; then
      continue
    fi
    found="$found $tool"
  done
  if [ "$(id -u)" -eq 0 ]; then
    found="$found sudo"
  fi
  echo "$found"
}

method_file() {
  case $os in
    macos) echo "$HOME/Library/Application Support/tabstage-installer/install-method" ;;
    *) echo "${XDG_DATA_HOME:-$HOME/.local/share}/tabstage/install-method" ;;
  esac
}

remember_method() {
  [ "$dry_run" -eq 0 ] || return 0
  file=$(method_file)
  mkdir -p "$(dirname "$file")"
  printf '%s\n' "$1" >"$file"
}

aur_helper() {
  if has_word "$tools" paru; then echo paru; else echo yay; fi
}

install_brew() {
  if brew list --cask tabstage >/dev/null 2>&1; then
    run brew upgrade --cask de-hv/tap/tabstage
  else
    run brew install --cask de-hv/tap/tabstage
  fi
}

install_native() {
  method=$1 file=$2
  case $method in
    apt) as_root apt-get install -y "$file" ;;
    dnf) as_root dnf install -y "$file" ;;
    zypper) as_root zypper --non-interactive install --allow-unsigned-rpm "$file" ;;
    pacman) as_root pacman -U "$file" ;;
  esac
}

uninstall() {
  method=""
  [ ! -f "$(method_file)" ] || method=$(head -n 1 "$(method_file)")
  if [ -z "$method" ]; then
    case $os in
      macos) method=dmg ;;
      *) method=appimage ;;
    esac
  fi
  say "Removing $APP_NAME (installed with: $(method_label "$method" || true))"
  case $method in
    apt) as_root apt-get remove -y tabstage ;;
    dnf) as_root dnf remove -y tabstage ;;
    zypper) as_root zypper --non-interactive remove tabstage ;;
    aur | pacman) as_root pacman -R tabstage-bin ;;
    brew) run brew uninstall --cask tabstage ;;
    dmg) run rm -rf "/Applications/$APP_NAME.app" "$HOME/Applications/$APP_NAME.app" ;;
    appimage)
      run rm -f "$HOME/.local/bin/tabstage" \
        "${XDG_DATA_HOME:-$HOME/.local/share}/applications/tabstage.desktop" \
        "${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/128x128/apps/tabstage.png"
      ;;
    *) fail "unknown install method '$method' in $(method_file)" ;;
  esac
  run rm -f "$(method_file)"
  say "Done. Your groups stay in the $APP_NAME data folder."
}

main() {
  version=""
  appimage=0
  no_brew=0
  dry_run=0
  remove=0
  while [ $# -gt 0 ]; do
    case $1 in
      --version)
        [ $# -ge 2 ] || fail "--version needs a value such as v0.1.0"
        version=$2
        shift
        ;;
      --system) ;;
      --appimage) appimage=1 ;;
      --no-brew) no_brew=1 ;;
      --uninstall) remove=1 ;;
      --dry-run) dry_run=1 ;;
      -h | --help)
        usage
        exit 0
        ;;
      *) fail "unknown option '$1' (see --help)" ;;
    esac
    shift
  done

  os=$(normalize_os "${TABSTAGE_OS:-$(uname -s)}")
  arch=$(normalize_arch "${TABSTAGE_ARCH:-$(uname -m)}")
  case $os in
    macos | linux) ;;
    *) fail "Tabstage only supports macOS and Linux (found $os)" ;;
  esac
  if [ "$appimage" -eq 1 ] && [ "$os" != linux ]; then
    fail "--appimage is only for Linux"
  fi

  if [ "$remove" -eq 1 ]; then
    uninstall
    exit 0
  fi

  family=""
  [ "$os" != linux ] || family=$(distro_family "${TABSTAGE_OS_RELEASE:-/etc/os-release}")
  if [ "${TABSTAGE_TOOLS+set}" = set ]; then
    tools=$TABSTAGE_TOOLS
  else
    tools=$(available_tools)
  fi
  flags=""
  [ "$appimage" -eq 0 ] || flags="$flags appimage"
  [ "$no_brew" -eq 0 ] || flags="$flags no-brew"
  [ -z "$version" ] || flags="$flags pinned"

  method=$(choose_method "$os" "$family" "$arch" "$flags" "$tools")
  if [ "$method" = aur ] && ! aur_has_package; then
    say "tabstage-bin is not in the AUR yet, using the release package instead"
    method=pacman
  fi
  kind=$(method_kind "$method")

  if [ "$os" = linux ]; then
    say "Detected: Linux $arch, distribution family ${family}"
  else
    say "Detected: macOS $arch"
  fi
  say "Installing $APP_NAME with $(method_label "$method")"
  [ "$dry_run" -eq 0 ] || say "Dry run, nothing will change. Commands:"

  tag=${version:-latest}
  file=""
  if [ "$kind" != none ]; then
    [ -n "${TABSTAGE_RELEASE_JSON:-}" ] || need curl
    release=$(fetch_release) || fail "could not read the release from GitHub"
    tag=$(printf '%s\n' "$release" | release_tag)
    urls=$(printf '%s\n' "$release" | asset_urls)
    url=$(pick_asset "$os" "$arch" "$kind" "$urls")
    if [ -z "$url" ] && [ "$kind" = pkg ]; then
      say "Release ${tag:-unknown} has no Arch package, installing the AppImage instead"
      method=appimage
      kind=app
      url=$(pick_asset "$os" "$arch" "$kind" "$urls")
    fi
    [ -n "$url" ] || fail "no $kind download for $os $arch in release ${tag:-unknown}"
    if [ "$dry_run" -eq 1 ]; then
      say "  download $url"
      file="./${url##*/}"
    else
      sums_url=$(printf '%s\n' "$urls" | grep '/SHA256SUMS$' | head -n 1 || true)
      dir=$(mktemp -d)
      trap 'rm -rf "$dir"' EXIT INT TERM
      file=$(download "$url" "$dir" "$sums_url")
    fi
  fi

  case $method in
    brew) install_brew ;;
    aur) run "$(aur_helper)" -S tabstage-bin ;;
    apt | dnf | zypper | pacman) install_native "$method" "$file" ;;
    dmg)
      if [ "$dry_run" -eq 1 ]; then say "  copy $APP_NAME.app to /Applications"; else install_macos "$file" "$dir"; fi
      ;;
    appimage)
      if [ "$dry_run" -eq 1 ]; then say "  install $file as ~/.local/bin/tabstage"; else install_appimage "$file" "$tag"; fi
      ;;
  esac

  remember_method "$method"
  if [ "$dry_run" -eq 1 ]; then
    say "$APP_NAME $tag: would install with $method"
  else
    say "Done. Open $APP_NAME from your applications."
  fi
}

if [ "${TABSTAGE_INSTALL_LIB:-}" != 1 ]; then
  main "$@"
fi
