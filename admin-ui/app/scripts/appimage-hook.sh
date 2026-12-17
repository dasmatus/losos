# shellcheck shell=bash
# Sourced by the LosOS AppImage's AppRun before the app starts (see
# linux-appimage.sh). Each fallback here is used only where the machine
# lacks the thing itself, so a desktop keeps its own libraries, fonts and
# GPU driver.

# Whether the machine has a library in one of the usual places.
losos_host_has() {
  local d
  for d in /usr/lib/x86_64-linux-gnu /usr/lib64 /usr/lib /lib/x86_64-linux-gnu /lib64; do
    [ -e "$d/$1" ] && return 0
  done
  return 1
}

# Whether the machine has a GPU driver behind EGL.
losos_host_has_egl_driver() {
  local f
  for f in /usr/share/glvnd/egl_vendor.d/*.json /etc/glvnd/egl_vendor.d/*.json; do
    [ -e "$f" ] && return 0
  done
  return 1
}

# Lend the app each bundled library the machine lacks, through a folder
# of links: the bundled folder as a whole would shadow the machine's own.
losos_links=""
for losos_lib in "$APPDIR"/usr/lib/losos-lend/*; do
  losos_name="${losos_lib##*/}"
  losos_host_has "$losos_name" && continue
  if [ -z "$losos_links" ]; then
    losos_links="$(mktemp -d "${XDG_RUNTIME_DIR:-/tmp}/losos-app.XXXXXX")"
  fi
  ln -s "$losos_lib" "$losos_links/$losos_name"
done
if [ -n "$losos_links" ]; then
  export LD_LIBRARY_PATH="$losos_links${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi

# No GPU driver at all: Mesa's software renderer, the one driver that
# needs no GPU.
if ! losos_host_has_egl_driver; then
  losos_mesa="$APPDIR/usr/lib/losos-mesa"
  export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}$losos_mesa"
  export __EGL_VENDOR_LIBRARY_FILENAMES="$losos_mesa/50_mesa.json"
  export __GLX_VENDOR_LIBRARY_NAME=mesa
  export LIBGL_DRIVERS_PATH="$losos_mesa/dri" LIBGL_ALWAYS_SOFTWARE=1
  export WEBKIT_DISABLE_DMABUF_RENDERER=1
fi

# No fontconfig setup on the machine: the bundled font.
if [ ! -e /etc/fonts/fonts.conf ]; then
  export FONTCONFIG_FILE="$APPDIR/usr/share/losos-fonts/fonts.conf"
fi

unset losos_links losos_lib losos_name losos_mesa
