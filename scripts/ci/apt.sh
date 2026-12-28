#!/usr/bin/env bash
# Install the Linux headers, Mesa and window tools that every Linux job needs.
#
# apt leaves a mirror that fails but stays with one that crawls: one took 11 minutes
# for 54 MB. The first download gets a time limit. After that the slow mirror is
# dropped, and the second try has no limit. Only downloads are ever interrupted.
set -euo pipefail

mirrors=/etc/apt/apt-mirrors.txt
packages=(
  clang-19 lld-19 libwayland-dev libxcb1-dev libxcb-randr0-dev libxkbcommon-dev
  libharfbuzz-dev libfreetype-dev libfontconfig1-dev fonts-dejavu-core
  mesa-vulkan-drivers libvulkan1 vulkan-tools xvfb xauth xdotool libwayland-bin
  wayland-protocols dbus-x11 at-spi2-core python3-dbus gsettings-desktop-schemas
)

download() {
  sudo "$@" bash -c 'apt-get update && apt-get install -y --no-install-recommends --download-only "$@"' \
    download "${packages[@]}"
}

if ! download timeout --kill-after=10 "${APT_LIMIT:-90}"; then
  # Runner images for ARM have no mirror list, so they retry the same host.
  if [ -f "$mirrors" ] && [ "$(grep -c . "$mirrors")" -gt 1 ]; then
    echo "::warning::Slow or broken package mirror, dropping $(head -n 1 "$mirrors")"
    sudo sed -i 1d "$mirrors"
  else
    echo "::warning::Slow or broken package mirror, trying it again"
  fi
  download env
fi
sudo apt-get install -y --no-install-recommends "${packages[@]}"
