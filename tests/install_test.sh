#!/bin/sh
# Tests for site/install.sh. Run: sh tests/install_test.sh
# They never download or install anything: the release JSON comes from a
# fixture and the OS and architecture are overridden.

set -u
ROOT=$(cd "$(dirname "$0")/.." && pwd)
FIXTURE="$ROOT/tests/fixtures/release.json"
failures=0
passed=0

# Load the functions without running the installer.
TABSTAGE_INSTALL_LIB=1
. "$ROOT/site/install.sh"
# The installer runs with `set -e`; the tests must keep going on failures.
set +e

check() {
  name=$1 expected=$2 actual=$3
  if [ "$expected" = "$actual" ]; then
    passed=$((passed + 1))
  else
    failures=$((failures + 1))
    printf 'FAIL %s\n  expected: %s\n  actual:   %s\n' "$name" "$expected" "$actual"
  fi
}

urls=$(asset_urls < "$FIXTURE")
base=https://github.com/de-hv/tabstage/releases/download/v0.1.0

check "macOS gets the universal dmg" "$base/Tabstage_0.1.0_universal.dmg" "$(pick_asset macos aarch64 app "$urls")"
check "Intel Mac gets the same dmg" "$base/Tabstage_0.1.0_universal.dmg" "$(pick_asset macos x86_64 app "$urls")"
check "Linux x86_64 gets the AppImage" "$base/Tabstage_0.1.0_amd64.AppImage" "$(pick_asset linux x86_64 app "$urls")"
check "Linux arm gets the arm AppImage" "$base/Tabstage_0.1.0_aarch64.AppImage" "$(pick_asset linux aarch64 app "$urls")"
check "--system on Debian gets the deb" "$base/Tabstage_0.1.0_amd64.deb" "$(pick_asset linux x86_64 deb "$urls")"
check "--system on arm Debian gets the arm deb" "$base/Tabstage_0.1.0_arm64.deb" "$(pick_asset linux aarch64 deb "$urls")"
check "--system on Fedora gets the rpm" "$base/Tabstage-0.1.0-1.x86_64.rpm" "$(pick_asset linux x86_64 rpm "$urls")"
check "Arch x86_64 gets the pkg.tar.zst" "$base/tabstage-bin-0.1.0-1-x86_64.pkg.tar.zst" "$(pick_asset linux x86_64 pkg "$urls")"
check "Arch arm has no pkg" "" "$(pick_asset linux aarch64 pkg "$urls")"
check "missing asset gives nothing" "" "$(pick_asset linux riscv64 app "$urls")"

check "x86_64 is normalized" "x86_64" "$(normalize_arch amd64)"
check "arm64 is normalized" "aarch64" "$(normalize_arch arm64)"
check "unknown arch is kept" "riscv64" "$(normalize_arch riscv64)"
check "Darwin is macos" "macos" "$(normalize_os Darwin)"
check "Linux is linux" "linux" "$(normalize_os Linux)"

sums=$(printf '%s  %s\n%s  %s\n' aaa Tabstage_0.1.0_universal.dmg bbb Tabstage_0.1.0_amd64.deb)
check "checksum lookup by file name" "bbb" "$(expected_sum Tabstage_0.1.0_amd64.deb "$sums")"
check "checksum lookup misses unknown files" "" "$(expected_sum other.dmg "$sums")"

check "release tag is read" "v0.1.0" "$(release_tag < "$FIXTURE")"

OSR="$ROOT/tests/fixtures/os-release"
check "Ubuntu is debian" debian "$(distro_family "$OSR/ubuntu")"
check "Linux Mint is debian" debian "$(distro_family "$OSR/linuxmint")"
check "Fedora is fedora" fedora "$(distro_family "$OSR/fedora")"
check "openSUSE Tumbleweed is suse" suse "$(distro_family "$OSR/opensuse-tumbleweed")"
check "CachyOS is arch" arch "$(distro_family "$OSR/cachyos")"
check "Arch is arch" arch "$(distro_family "$OSR/arch")"
check "Alpine is unknown" unknown "$(distro_family "$OSR/unknown")"
check "missing os-release is unknown" unknown "$(distro_family "$OSR/missing")"

check "debian with sudo uses apt" apt "$(choose_method linux debian x86_64 "" "sudo")"
check "fedora with sudo uses dnf" dnf "$(choose_method linux fedora x86_64 "" "sudo")"
check "suse with sudo uses zypper" zypper "$(choose_method linux suse x86_64 "" "sudo")"
check "arch with paru uses the AUR" aur "$(choose_method linux arch x86_64 "" "sudo paru")"
check "arch with yay uses the AUR" aur "$(choose_method linux arch x86_64 "" "sudo yay")"
check "arch without helper uses pacman" pacman "$(choose_method linux arch x86_64 "" "sudo")"
check "pinned arch skips the AUR" pacman "$(choose_method linux arch x86_64 "pinned" "sudo paru")"
check "arm arch uses the AppImage" appimage "$(choose_method linux arch aarch64 "" "sudo paru")"
check "--appimage wins" appimage "$(choose_method linux debian x86_64 "appimage" "sudo")"
check "no sudo uses the AppImage" appimage "$(choose_method linux debian x86_64 "" "")"
check "unknown family uses the AppImage" appimage "$(choose_method linux unknown x86_64 "" "sudo")"
check "macOS with brew uses brew" brew "$(choose_method macos "" aarch64 "" "brew")"
check "macOS --no-brew uses the dmg" dmg "$(choose_method macos "" aarch64 "no-brew" "brew")"
check "macOS pinned uses the dmg" dmg "$(choose_method macos "" aarch64 "pinned" "brew")"
check "macOS without brew uses the dmg" dmg "$(choose_method macos "" aarch64 "" "")"

dry_run_for() {
  fixture=$1 tools=$2
  shift 2
  TABSTAGE_RELEASE_JSON="$FIXTURE" TABSTAGE_OS=Linux TABSTAGE_ARCH=x86_64 \
    TABSTAGE_OS_RELEASE="$OSR/$fixture" TABSTAGE_TOOLS="$tools" sh "$ROOT/site/install.sh" --dry-run "$@" 2>&1
}

contains() {
  name=$1 text=$2 needle=$3
  case $text in
    *"$needle"*) passed=$((passed + 1)) ;;
    *) failures=$((failures + 1)); printf 'FAIL %s\n  missing: %s\n  in: %s\n' "$name" "$needle" "$text" ;;
  esac
}

contains "Ubuntu dry run" "$(dry_run_for ubuntu sudo)" "sudo apt-get install -y ./Tabstage_0.1.0_amd64.deb"
contains "Mint dry run" "$(dry_run_for linuxmint sudo)" "sudo apt-get install -y ./Tabstage_0.1.0_amd64.deb"
contains "Fedora dry run" "$(dry_run_for fedora sudo)" "sudo dnf install -y ./Tabstage-0.1.0-1.x86_64.rpm"
contains "openSUSE dry run" "$(dry_run_for opensuse-tumbleweed sudo)" "sudo zypper --non-interactive install --allow-unsigned-rpm ./Tabstage-0.1.0-1.x86_64.rpm"
contains "CachyOS with paru dry run" "$(TABSTAGE_AUR=yes dry_run_for cachyos "sudo paru")" "paru -S tabstage-bin"
contains "paru without the AUR package uses the release package" "$(TABSTAGE_AUR=no dry_run_for cachyos "sudo paru")" "sudo pacman -U ./tabstage-bin-0.1.0-1-x86_64.pkg.tar.zst"
NO_PKG=$(mktemp)
grep -v 'pkg.tar.zst' "$FIXTURE" >"$NO_PKG"
contains "a release without the Arch package falls back to the AppImage" \
  "$(FIXTURE=$NO_PKG dry_run_for arch sudo)" "install ./Tabstage_0.1.0_amd64.AppImage as ~/.local/bin/tabstage"
rm -f "$NO_PKG"
contains "Arch without helper dry run" "$(dry_run_for arch sudo)" "sudo pacman -U ./tabstage-bin-0.1.0-1-x86_64.pkg.tar.zst"
contains "unknown distro dry run" "$(dry_run_for unknown sudo)" "$base/Tabstage_0.1.0_amd64.AppImage"
contains "--appimage dry run" "$(dry_run_for ubuntu sudo --appimage)" "$base/Tabstage_0.1.0_amd64.AppImage"

system=$(dry_run_for ubuntu sudo --system)
status=$?
check "--system still parses" "0" "$status"
contains "--system installs the native package" "$system" "apt-get install"

unsupported=$(TABSTAGE_RELEASE_JSON="$FIXTURE" TABSTAGE_OS=FreeBSD TABSTAGE_ARCH=x86_64 sh "$ROOT/site/install.sh" --dry-run 2>&1)
status=$?
check "unsupported OS fails" "1" "$status"
case $unsupported in
  *"only supports macOS and Linux"*) passed=$((passed + 1)) ;;
  *) failures=$((failures + 1)); printf 'FAIL unsupported OS message: %s\n' "$unsupported" ;;
esac

printf '%s passed, %s failed\n' "$passed" "$failures"
[ "$failures" -eq 0 ]
