#!/usr/bin/env bash
set -euo pipefail

release="$PWD/scripts/release.sh"
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
cd "$work"
export PATH="$PWD:$PATH" CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$PWD/target"

# Exercise real Cargo files. Keep Git history, tag pushes, and GitHub responses local.
mkdir src
echo 'fn main() {}' >src/main.rs
printf '[package]\nname = "scoutly"\nversion = "0.6.0-beta.2"\nedition = "2024"\n' >Cargo.toml
cargo generate-lockfile
printf '## v0.5.0\n\n- Stable notes.\n\n## v0.5.0-beta.1\n\n- Older beta.\n' >older
printf '## v0.6.0-beta.2\n\n### Added\n\n- Previous notes.\n\n' >CHANGELOG.md
cat older >>CHANGELOG.md
cat >git <<'GIT'
#!/usr/bin/env bash
set -eu
case "$1 $2" in
    'rev-parse HEAD') echo abc ;;
    'rev-parse origin/main') echo "${REMOTE_SHA:-abc}" ;;
    'branch --show-current') echo main ;;
    'status --porcelain' | 'fetch --tags' | 'tag --list') ;;
    'describe --tags') echo v0.5.0 ;;
    'cliff --use-branch-tags')
        echo "$*" >cliff-args
        while [[ $1 != --tag ]]; do shift; done
        printf '## %s\n\n- New notes.\n\n' "$2" >new
        cat new CHANGELOG.md >combined
        mv combined CHANGELOG.md
        ;;
    'tag v0.6.0' | 'push --no-follow-tags') echo "$*" >>published ;;
    *) echo "Unexpected git command: $*" >&2; exit 1 ;;
esac
GIT
printf '#!/usr/bin/env bash\ncat ci.json\n' >gh
chmod +x git gh

expect_failure() {
    local message=$1
    shift
    if bash "$release" "$@" >output 2>&1 || ! grep -Fq "$message" output; then
        echo "Expected $* to fail with '$message'." >&2
        cat output >&2
        exit 1
    fi
}

for version in v1.0.0 1.0 01.0.0 1.0.0-beta.01 1.0.0-rc.1; do
    expect_failure "Expected X.Y.Z" prepare "$version"
done
expect_failure "must be newer" prepare 0.6.0-beta.1
expect_failure "must be newer" prepare 0.6.0-beta.2

mkdir original
cp Cargo.toml Cargo.lock CHANGELOG.md original/
echo 'compile_error!("test rollback");' >src/main.rs
expect_failure "test rollback" prepare 0.6.0-beta.10
expect_failure "test rollback" prepare 0.6.0
for file in Cargo.toml Cargo.lock CHANGELOG.md; do
    cmp "original/$file" "$file"
done

echo 'fn main() {}' >src/main.rs
bash "$release" prepare 0.6.0-beta.10
grep -Fq -- '--use-branch-tags --unreleased' cliff-args
cat new original/CHANGELOG.md | cmp - CHANGELOG.md
bash "$release" prepare 0.6.0
grep -Fq -- 'v0.5.0..HEAD --ignore-tags' cliff-args
cat new older | cmp - CHANGELOG.md
expect_failure "must be newer" prepare 0.6.0-beta.11
cp Cargo.lock current.lock
cp original/Cargo.lock Cargo.lock
expect_failure "scoutly@0.6.0" verify v0.6.0
cp current.lock Cargo.lock

cp CHANGELOG.md notes
cat notes >>CHANGELOG.md
expect_failure "Expected a single" verify v0.6.0
cat original/CHANGELOG.md notes >CHANGELOG.md
expect_failure "Expected a single" verify v0.6.0
printf '## v0.6.0\n[Compare versions](url)\n' >CHANGELOG.md
expect_failure "Expected a single" verify v0.6.0
cp notes CHANGELOG.md

for run in '[]' \
    '[{"headSha":"def","status":"completed","conclusion":"success"}]' \
    '[{"headSha":"abc","status":"queued","conclusion":null}]' \
    '[{"headSha":"abc","status":"completed","conclusion":"failure"}]'; do
    echo "$run" >ci.json
    expect_failure "CI run" publish 0.6.0
    expect_failure "CI run" verify v0.6.0
done
echo '[{"headSha":"abc","status":"completed","conclusion":"success"}]' >ci.json
REMOTE_SHA=def expect_failure "must match origin/main" publish 0.6.0
bash "$release" verify v0.6.0
[[ ! -e published ]]
bash "$release" publish 0.6.0
printf 'tag v0.6.0 abc\npush --no-follow-tags origin refs/tags/v0.6.0\n' | cmp - published
echo "Release checks passed."
