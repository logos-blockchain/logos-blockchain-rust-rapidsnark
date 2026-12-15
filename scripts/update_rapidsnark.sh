#!/usr/bin/env bash
# Pins a Logos rapidsnark release in crates/. See CONTRIBUTING.md § Rapidsnark.
set -euo pipefail

readonly REPO="logos-blockchain/logos-blockchain-rapidsnark"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VERSION_FILE="$ROOT/crates/download_rapidsnark.sh"
SUMS_FILE="$ROOT/crates/SHA256SUMS"
LOCK_FILE="$ROOT/flake.lock"

# Prints "<hash>  <archive>" for each archive of the release.
fetch_release_sums() {
  local tag="$1"
  gh release view "$tag" --repo "$REPO" --json assets \
    --jq '.assets[] | select(.name | endswith(".tar.gz")) | "\(.digest[7:])  \(.name)"'
}

# Prints the value of a variable set in VERSION_FILE.
pinned_variable() {
  local name="$1"
  sed -n "s/^$name=//p" "$VERSION_FILE"
}

# Prints the logos-nix commit of the flake.lock in stdin.
logos_nix_rev() {
  jq -er '.nodes["logos-nix"].locked.rev'
}

# Prints the logos-nix commit that the release was built with.
fetch_release_logos_nix_rev() {
  local tag="$1"
  gh api "repos/$REPO/contents/flake.lock?ref=$tag" -H 'Accept: application/vnd.github.raw' | logos_nix_rev
}

set_suffix() {
  local suffix="$1"
  sed -i.bak "s/^LOGOS_RAPIDSNARK_SUFFIX=.*/LOGOS_RAPIDSNARK_SUFFIX=$suffix/" "$VERSION_FILE"
  rm "$VERSION_FILE.bak"
}

# The iden3 version comes from upstream syncs, so this script doesn't change it.
check_iden3_version() {
  local tag="$1" version
  version=$(pinned_variable RAPIDSNARK_VERSION)
  if [[ "$tag" != "$version"-logos.* ]]; then
    echo "$tag is not a release of $version, the RAPIDSNARK_VERSION in $VERSION_FILE." >&2
    return 1
  fi
}

check_sums() {
  local tag="$1" sums="$2"
  if [ -z "$sums" ]; then
    echo "No archives in release $tag." >&2
    return 1
  fi
}

# The Windows libraries must be linked with the MinGW that built them.
check_logos_nix() {
  local ours="$1" theirs="$2"
  if [ "$ours" != "$theirs" ]; then
    echo "logos-nix is at $ours in flake.lock, but the release uses $theirs. To fix it, run:" >&2
    echo "  nix flake lock --override-input logos-nix github:logos-co/logos-nix/$theirs" >&2
    return 1
  fi
}

main() {
  if [ $# -ne 1 ]; then
    echo "usage: $0 <tag>" >&2
    exit 1
  fi

  local tag="$1" sums our_rev release_rev
  check_iden3_version "$tag"

  sums=$(fetch_release_sums "$tag")
  check_sums "$tag" "$sums"

  our_rev=$(logos_nix_rev < "$LOCK_FILE")
  release_rev=$(fetch_release_logos_nix_rev "$tag")
  check_logos_nix "$our_rev" "$release_rev"

  set_suffix "${tag#"$(pinned_variable RAPIDSNARK_VERSION)-"}"
  echo "$sums" > "$SUMS_FILE"
  echo "Pinned $tag. Review the changes with git diff."
}

main "$@"
