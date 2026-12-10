#!/usr/bin/env bash
# Regenerate the LPC51U68 PAC from the SVD in svd/.
#
# Source of svd/LPC51U68.svd: NXP CMSIS device pack NXP.LPC51U68_DFP 25.06.00
#   https://mcuxpresso.nxp.com/cmsis_pack/repo/NXP.LPC51U68_DFP.25.06.00.pack
#   (pack sha256 31557ae3c808186aae9bf9ffd9117dcb117b0675c548ba98df9c31b57cfe2a52)
#   file devices/LPC51U68/LPC51U68.xml, renamed and converted from CRLF to LF
#   line endings, otherwise unchanged:
#     in the pack (CRLF): sha256 a521ea42e9e253914a4bf1de9923fb5cd16484e8da90ebeff0ddaa21430946ee
#     svd/ (LF):          sha256 506de626f97ed455ae12c81380f8962162e6b1ddaed2301c23950fa3b1ce6909
#   Licence: BSD-3-Clause, copyright NXP (see LICENSE and the <licenseText>
#   element inside the SVD).
#
# Pinned tool versions (install with `cargo install --locked`):
#   svd2rust 0.37.1, form 0.13.0, rustfmt from rust-toolchain.toml.
set -euo pipefail
cd "$(dirname "$0")"

want_svd=506de626f97ed455ae12c81380f8962162e6b1ddaed2301c23950fa3b1ce6909
if [[ $(sha256sum svd/LPC51U68.svd | cut -d' ' -f1) != "$want_svd" ]]; then
    echo "svd/LPC51U68.svd is not NXP's file (see the header of this script)" >&2
    exit 1
fi

want_svd2rust="svd2rust 0.37.1"
have=$(svd2rust --version | cut -d' ' -f1-2)
if [[ "$have" != "$want_svd2rust" ]]; then
    echo "expected $want_svd2rust, found $have" >&2
    exit 1
fi

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

(cd "$work" && svd2rust -i "$OLDPWD/svd/LPC51U68.svd" --target cortex-m)
rm -rf -- src
form -i "$work/lib.rs" -o src
cp "$work/build.rs" build.rs
cp "$work/device.x" device.x
rustfmt --edition 2021 src/lib.rs build.rs
echo "PAC regenerated."
