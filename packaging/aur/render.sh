#!/bin/sh
# Renders PKGBUILD.in. Usage: render.sh VERSION DEB_SHA256 > PKGBUILD
set -eu
dir=$(cd "$(dirname "$0")" && pwd)
sed -e "s/@VERSION@/$1/" -e "s/@SHA256@/$2/" "$dir/PKGBUILD.in"
