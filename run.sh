#!/usr/bin/env bash
set -euo pipefail

# On Linux systems where runtime libraries (libfontconfig.so.1, libxkbcommon.so.0,
# libxkbcommon-x11.so.0) are installed without their -dev pkg-config packages,
# create a cached temporary pkg-config shim so Cargo links cleanly without rebuilds.
if [[ "$(uname -s)" == "Linux" ]]; then
    if ! pkg-config --exists fontconfig xkbcommon xkbcommon-x11 2>/dev/null; then
        SHIM_DIR="${TMPDIR:-/tmp}/grand-gpui-syslibs"
        mkdir -p "${SHIM_DIR}/lib"

        find_so() {
            ldconfig -p | awk -v lib="$1" '$1 == lib && $2 ~ /x86-64/ { print $NF; exit }'
        }

        if [[ ! -f "${SHIM_DIR}/fontconfig.pc" ]]; then
            FC_SO="$(find_so libfontconfig.so.1)"
            XKB_SO="$(find_so libxkbcommon.so.0)"
            XKB_X11_SO="$(find_so libxkbcommon-x11.so.0)"

            if [[ -n "$FC_SO" && -n "$XKB_SO" && -n "$XKB_X11_SO" ]]; then
                ln -sf "$FC_SO" "${SHIM_DIR}/lib/libfontconfig.so"
                ln -sf "$XKB_SO" "${SHIM_DIR}/lib/libxkbcommon.so"
                ln -sf "$XKB_X11_SO" "${SHIM_DIR}/lib/libxkbcommon-x11.so"

                cat > "${SHIM_DIR}/fontconfig.pc" <<EOF
Name: Fontconfig
Description: Font configuration and customization library
Version: 2.15.0
Libs: -L${SHIM_DIR}/lib -lfontconfig
Cflags:
EOF
                cat > "${SHIM_DIR}/xkbcommon.pc" <<EOF
Name: xkbcommon
Description: XKB API common to servers and clients
Version: 1.6.0
Libs: -L${SHIM_DIR}/lib -lxkbcommon
Cflags:
EOF
                cat > "${SHIM_DIR}/xkbcommon-x11.pc" <<EOF
Name: xkbcommon-x11
Description: XKB API common to servers and clients - X11 support
Version: 1.6.0
Libs: -L${SHIM_DIR}/lib -lxkbcommon-x11
Cflags:
EOF
            fi
        fi

        if [[ -f "${SHIM_DIR}/fontconfig.pc" ]]; then
            export PKG_CONFIG_PATH="${SHIM_DIR}${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
            export RUSTFLAGS="-L ${SHIM_DIR}/lib ${RUSTFLAGS:-}"
        fi
    fi
fi

# Request a low-latency 128-frame (~2.7 ms at 48 kHz) PipeWire quantum unless overridden.
export PIPEWIRE_LATENCY="${PIPEWIRE_LATENCY:-128/48000}"

exec cargo run "$@"
