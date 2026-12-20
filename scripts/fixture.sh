#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
umask 077
mkdir -p evidence-private
dv="$HOME/discourse/dv/dv"
"$dv" copy scripts/site.rb headless:/tmp/cortex-site.rb
"$dv" copy scripts/site.sh headless:/tmp/cortex-site.sh
"$dv" run --name headless -- bash /tmp/cortex-site.sh "$1"
"$dv" copy headless:/tmp/cortex-fixture.json evidence-private/site.json
chmod 600 evidence-private/site.json
