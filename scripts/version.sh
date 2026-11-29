#!/usr/bin/env bash
# Release version = major.minor from package.json + number of commits on main.
# Every push therefore gets a higher version, so installed apps see it as an update.
set -euo pipefail
base=$(node -p "require('./package.json').version.split('.').slice(0,2).join('.')")
count=$(git rev-list --count HEAD)
echo "$base.$count"
