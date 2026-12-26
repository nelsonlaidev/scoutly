#!/usr/bin/env bash
set -euo pipefail

: "${SCOUTLY_TARGET:?Provide a target URL}"
work=$(mktemp -d "$RUNNER_TEMP/scoutly.XXXXXXXX")
binary=scoutly
if [[ "$SCOUTLY_VERSION" != local ]]; then
  if [[ ! "$SCOUTLY_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-beta\.[0-9]+)?$ ]]; then
    echo "Specify an exact Scoutly version without v, or local." >&2
    exit 2
  fi

  case "$RUNNER_ARCH" in
    X64) arch=x86_64 ;;
    ARM64) arch=aarch64 ;;
    *) echo "Unsupported runner architecture $RUNNER_ARCH" >&2; exit 2 ;;
  esac
  case "$RUNNER_OS" in
    Linux) platform=unknown-linux-gnu ;;
    macOS) platform=apple-darwin ;;
    *) echo "Use a Linux or macOS runner." >&2; exit 2 ;;
  esac

  package="scoutly-$arch-$platform"
  url="https://github.com/nelsonlaidev/scoutly/releases/download/v$SCOUTLY_VERSION/$package.tar.xz"
  (
    cd "$work"
    curl --proto '=https' --retry 3 -fsSL "$url" -o "$package.tar.xz"
    curl --proto '=https' --retry 3 -fsSL "$url.sha256" -o "$package.tar.xz.sha256"
    read -r checksum _ < "$package.tar.xz.sha256"
    [[ "$checksum" =~ ^[a-fA-F0-9]{64}$ ]]
    printf '%s  %s\n' "$checksum" "$package.tar.xz" | shasum -a 256 -c -
    tar -xJf "$package.tar.xz" "$package/scoutly"
  )
  binary="$work/$package/scoutly"
fi

args=(--format=json --progress=never)
if [[ -n "$SCOUTLY_CONFIG" ]]; then args+=("--config=$SCOUTLY_CONFIG"); fi
if [[ -n "$SCOUTLY_FAIL_ON" ]]; then args+=("--fail-on=$SCOUTLY_FAIL_ON"); fi
if [[ -n "$SCOUTLY_BASELINE" ]]; then args+=("--baseline=$SCOUTLY_BASELINE"); fi

status=0
"$binary" "${args[@]}" -- "$SCOUTLY_TARGET" > "$work/report.json" || status=$?
echo "exit-code=$status" >> "$GITHUB_OUTPUT"
if [[ -s "$work/report.json" ]]; then
  echo "report-path=$work/report.json" >> "$GITHUB_OUTPUT"
fi
exit "$status"
