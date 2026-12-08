#!/usr/bin/env bash
set -euo pipefail

# Fail when code outside the CDP URL helper builds a CDP URL via text joins.
# Mirrors upstream tools/cdp-url-guard/check.py without requiring Python.

if ! command -v rg >/dev/null 2>&1; then
  echo "check_cdp_urls.sh requires ripgrep (rg)" >&2
  exit 2
fi

if ! rg --pcre2-version >/dev/null 2>&1; then
  echo "check_cdp_urls.sh requires ripgrep built with PCRE2 support" >&2
  exit 2
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

RULE_CDP_DOMAIN='\.cdp\.(browser-use|eu\.browser-use|fuego)'
RULE_DRIVER_PORT=':6969\b|USE_BROWSER_API_PORT(?!\s*(:\s*)?(\w+\s*)?:?=[^=])'
RULE_JSON_JOIN='(\+=?\s*["'\''`]|}|%s|%v|push_str\(\s*")/json/(version|list)|(new URL\(\s*["'\''`]|urljoin\(.*["'\''])/?json/(version|list)'
RULE_HOST_READ='//[^"'\''`\n]*(\{[^}]*|%\(\w*|(%s|\{\})[^"'\''`\n]*["'\''`]\s*(,|%|\.format\()[^\n]*|["'\''`]\s*\+\s*[\w.\[\]()]*)((?<![A-Za-z])(host|hostname|netloc|origin)|Host|HostName|Hostname|Netloc|Origin|(?<![A-Za-z])(HOST|HOSTNAME|NETLOC|ORIGIN))\b'

is_skipped_path() {
  local path="$1"
  case "$path" in
    rust/crates/bh-discovery/src/cdp_urls.rs|scripts/check_cdp_urls.sh)
      return 0
      ;;
  esac
  if ! printf '%s\n' "$path" | rg -q '\.(rs|py|js|mjs|cjs|ts|sh|html)$'; then
    return 0
  fi
  if printf '%s\n' "$path" | rg -q '((^|/)test_[^/]*\.py|_test\.py|_test\.rs|\.test\.[A-Za-z0-9_]+|\.spec\.[A-Za-z0-9_]+)$|(^|/)(tests?|__tests__|testdata|fixtures)/'; then
    return 0
  fi
  return 1
}

emit_source_body() {
  local path="$1"
  case "$path" in
    *.rs)
      awk '/^[[:space:]]*#\[cfg\(test\)\]/ { exit } { print }' "$path"
      ;;
    *)
      cat "$path"
      ;;
  esac
}

failures=0

scan_rule() {
  local path="$1"
  local name="$2"
  local pattern="$3"
  local body="$4"
  local matches
  matches="$(printf '%s\n' "$body" | rg -n --pcre2 -e "$pattern" || true)"
  if [ -z "$matches" ]; then
    return
  fi
  while IFS= read -r match; do
    [ -z "$match" ] && continue
    local line_no="${match%%:*}"
    local raw_line="${match#*:}"
    local trimmed
    trimmed="$(printf '%s' "$raw_line" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//' | cut -c1-160)"
    printf '%s:%s: %s: %s\n' "$path" "$line_no" "$name" "$trimmed"
    failures=$((failures + 1))
  done <<< "$matches"
}

check_file() {
  local path="$1"
  [ -f "$path" ] || return
  if is_skipped_path "$path"; then
    return
  fi
  local body
  body="$(emit_source_body "$path")"
  [ -z "$body" ] && return

  scan_rule "$path" "our CDP domain" "$RULE_CDP_DOMAIN" "$body"
  scan_rule "$path" "driver port joined to a URL" "$RULE_DRIVER_PORT" "$body"
  scan_rule "$path" "/json path joined to a URL" "$RULE_JSON_JOIN" "$body"
  if printf '%s\n' "$body" | rg -qi 'cdp'; then
    scan_rule "$path" "URL built from a host read" "$RULE_HOST_READ" "$body"
  fi
}

if [ "$#" -gt 0 ]; then
  for arg in "$@"; do
    check_file "$arg"
  done
else
  while IFS= read -r path; do
    [ -z "$path" ] && continue
    check_file "$path"
  done < <(git ls-files --cached --others --exclude-standard)
fi

if [ "$failures" -gt 0 ]; then
  printf '\nBuild CDP URLs with cdp_path() from rust/crates/bh-discovery/src/cdp_urls.rs, so the ?token= query stays.\n'
  exit 1
fi
