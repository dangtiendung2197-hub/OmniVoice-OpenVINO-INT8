#!/bin/sh
# Apply the v1.0.1 notices to the original, verified v1.0.0 distribution.
set -eu
src=$(CDPATH= cd "$(dirname "$0")" && pwd)
cd "${1:-OpenVINO INT8}"
test -f model/int8.xml
test -f omni-hybrid
if cmp -s SHA256SUMS "$src/distribution/SHA256SUMS"; then
    sha256sum -c SHA256SUMS
    exit 0
fi
sha256sum -c "$src/distribution/v1.0.0-manifest.sha256"
sha256sum -c SHA256SUMS
cp "$src/NOTICE" "$src/MODEL_LICENSE.md" "$src/distribution/README.md" .
cp -R "$src/licenses/." licenses/
sha256sum -c "$src/distribution/SHA256SUMS"
cp "$src/distribution/SHA256SUMS" .