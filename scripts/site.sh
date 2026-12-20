#!/usr/bin/env bash
set -euo pipefail
cd /tmp/cortex-site
export DISCOURSE_DEV_DB=cortex_disposable DISCOURSE_HEADLESS=true DISCOURSE_REDIS_DB=12 DISCOURSE_MESSAGE_BUS_REDIS_DB=12
case "$1" in
  ember) export UNICORN_BIND_ALL=1 UNICORN_WORKERS=1 DISCOURSE_HEADLESS=false DISCOURSE_MAX_ADMIN_API_REQS_PER_MINUTE=1500; exec bin/rails s -p 4593 >/tmp/cortex-ember.log 2>&1 ;;
  serve)
    export UNICORN_BIND_ALL=1 UNICORN_WORKERS=1
    export DISCOURSE_MAX_ADMIN_API_REQS_PER_MINUTE=1500
    DISCOURSE_RELATIVE_URL_ROOT=/forum bin/rails s -p 4592 >/tmp/cortex-prefix.log 2>&1 &
    exec bin/rails s -p 4591 >/tmp/cortex-root.log 2>&1 ;;
  *) FIXTURE="$1" bin/rails runner /tmp/cortex-site.rb ;;
esac
