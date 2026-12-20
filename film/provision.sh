#!/usr/bin/env bash
set -eu
: "${CORTEX_DISPOSABLE_ORIGIN:?set disposable origin}"
[[ "$CORTEX_DISPOSABLE_ORIGIN" == http://127.0.0.1:4591 ]]
dv="$HOME/discourse/dv/dv"
"$dv" copy film/seed.rb headless:/tmp/cortex-seed.rb
"$dv" run --name headless -- bash -lc 'cd /tmp/cortex-site && DISCOURSE_DEV_DB=cortex_disposable DISCOURSE_HEADLESS=true DISCOURSE_REDIS_DB=12 DISCOURSE_MESSAGE_BUS_REDIS_DB=12 bin/rails runner /tmp/cortex-seed.rb'
umask 077
"$dv" copy headless:/tmp/cortex-fixture.json evidence-private/site.json
chmod 600 evidence-private/site.json
