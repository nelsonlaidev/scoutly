#!/usr/bin/env bash
set -euo pipefail

die() {
    echo "$*" >&2
    exit 1
}

package_version() {
    cargo metadata --locked --no-deps --format-version 1 |
        jq -er '.packages[] | select(.name == "scoutly") | .version'
}

verify_release() {
    local manifest
    manifest=$(package_version)
    [[ $manifest == "$version" ]] || die "Expected scoutly $version in Cargo.toml."
    # Metadata with --no-deps alone does not validate the locked package version.
    cargo pkgid --locked -p "scoutly@$version" >/dev/null

    awk -v tag="$tag" '
        /^## +/ {
            section++
            if ($2 == tag && NF == 2) {
                matches++
                if (section == 1) first = 1
            }
            next
        }
        section == 1 && !/^(#|\[Compare |\[View |[[:space:]]*$)/ { notes = 1 }
        END { exit !(matches == 1 && notes && first) }
    ' CHANGELOG.md || die "Expected a single ## $tag entry with notes at the top of CHANGELOG.md."
}

prepare_release() {
    local current previous
    local -a history_args
    current=$(package_version)
    # Compare the three numeric components, then stable status, then beta number.
    jq -en --arg current "$current" --arg next "$version" '
        def version_key:
            split("-beta.") |
            (.[0] | split(".") | map(tonumber)) + [.[1] == null, (.[1] // "0" | tonumber)];
        ($next | version_key) > ($current | version_key)
    ' >/dev/null || die "The release version must be newer than $current."
    if grep -Fxq "## $tag" CHANGELOG.md; then
        die "CHANGELOG.md already contains $tag."
    fi

    backup=$(mktemp -d)
    cp Cargo.toml Cargo.lock CHANGELOG.md "$backup/"
    trap 'cp "$backup"/Cargo.toml "$backup"/Cargo.lock "$backup"/CHANGELOG.md . && rm -r "$backup"' EXIT

    if [[ $version == *-beta.* ]]; then
        history_args=(--unreleased)
    else
        previous=$(git describe --tags --abbrev=0 --match 'v[0-9]*' --exclude 'v*-*')
        history_args=("$previous..HEAD" --ignore-tags '^v[0-9]+\.[0-9]+\.[0-9]+-beta\.[0-9]+$')

        # The stable notes already cover this version's beta commits.
        awk -v tag="$tag" '
            /^## +/ {
                title = $2
                skip = NF == 2 && sub(/-beta\.[0-9]+$/, "", title) && title == tag
            }
            !skip
        ' "$backup/CHANGELOG.md" >CHANGELOG.md
    fi

    git cliff --use-branch-tags "${history_args[@]}" --tag "$tag" --prepend CHANGELOG.md
    sed "/^\[package\]$/,/^\[/s/^version = \".*\"$/version = \"$version\"/" \
        "$backup/Cargo.toml" >Cargo.toml
    cargo check
    verify_release
    trap - EXIT
    rm -r "$backup"
    echo "Review the release notes and version changes before committing chore(release): $tag"
}

check_ci() {
    gh run list --workflow ci.yml --branch main --event push --commit "$sha" \
        --limit 1 --json headSha,status,conclusion |
        jq -e --arg sha "$sha" '
            . == [{headSha: $sha, status: "completed", conclusion: "success"}]
        ' >/dev/null || die "The latest main push CI run for $sha must have succeeded."
}

[[ $# == 2 ]] || die "Usage: release.sh prepare|publish VERSION or release.sh verify TAG"
action=$1
case "$action" in
    prepare | publish) version=$2 ;;
    verify)
        [[ $2 == v* ]] || die "Expected a release tag starting with v."
        version=${2#v}
        ;;
    *) die "Unknown release action: $action" ;;
esac
number='(0|[1-9][0-9]*)'
pattern="^$number\.$number\.$number(-beta\.$number)?$"
[[ $version =~ $pattern ]] || die "Expected X.Y.Z or X.Y.Z-beta.N."
tag="v$version"
sha=$(git rev-parse HEAD)

if [[ $action != verify ]]; then
    branch=$(git branch --show-current)
    [[ $branch == main ]] || die "Switch to main first."
    changes=$(git status --porcelain)
    [[ -z $changes ]] || die "Commit or set aside local changes first."
    git fetch --tags origin refs/heads/main:refs/remotes/origin/main
    existing=$(git tag --list "$tag")
    [[ -z $existing ]] || die "Tag $tag already exists."
    if [[ $action == prepare ]]; then
        prepare_release
        exit 0
    fi
    remote=$(git rev-parse origin/main)
    [[ $sha == "$remote" ]] || die "Local HEAD must match origin/main."
fi

verify_release
check_ci
if [[ $action == publish ]]; then
    git tag "$tag" "$sha"
    git push --no-follow-tags origin "refs/tags/$tag"
fi
