# Contributing

## Pre-commit

[pre-commit](https://pre-commit.com/) runs most of the lints that CI runs.
It's optional, but it's the easiest way to catch issues before you push.

To install the hooks, run:

```bash
pre-commit install
```

They then run on every commit. To run them on all files, run:

```bash
pre-commit run --all-files
```

`taplo`, `cargo-deny`, `cargo-machete`, `markdownlint-cli` and `zizmor` are pinned in two places that must stay in sync:

- `.pre-commit-config.yaml` (hook `rev`), except `taplo`, which is pinned in `hooks/taplo.sh` (`VERSION`).
- `.github/workflows/lint.yml`.

`cargo-hack` is pinned in `hooks/cargo_hack.sh` (`VERSION`) and `.github/workflows/build-and-test.yml` (`tool`).
Keep them in sync.

## Fork maintenance

This repository is a fork of [zkmopro/rust-rapidsnark](https://github.com/zkmopro/rust-rapidsnark).

### Remotes

```bash
git remote add upstream https://github.com/zkmopro/rust-rapidsnark.git
```

- `origin`: this repository.
- `upstream`: zkmopro/rust-rapidsnark.

### Branches

- `logos/v<x.y.z>`: our changes on top of upstream's `v<x.y.z>` tag, one branch per upstream version.
    The newest one is the default branch, and all work targets it.
- `zkmopro/main`: an exact copy of upstream's `main`. Only ever fast-forwarded, never committed to.

`logos/*` branches are never rewritten, so their tags stay in their history.
PRs are squash-merged, so each one is a single commit that is easy to rebase onto a new upstream version.
PR titles must follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), e.g.
`fix: reject a malformed zkey`.
CI checks this, because the title becomes the commit message.

### Syncing with upstream

1. Fast-forward `zkmopro/main` to `upstream/main` and push it.

   > [!NOTE]
   > If the fast-forward fails, something was committed to `zkmopro/main`.
   > Move it to a branch off the newest `logos/*` branch and reset `zkmopro/main` to `upstream/main`.

2. When upstream tags a new version, e.g. `v0.1.5`, branch off the newest `logos/*` branch and rebase it onto the tag:

   ```bash
   git fetch origin
   git fetch upstream --tags
   git switch -c logos/v0.1.5 origin/logos/v0.1.4
   git rebase --onto v0.1.5 v0.1.4
   git push origin logos/v0.1.5
   ```

3. Make `logos/v0.1.5` the default branch. `logos/v0.1.4` stays as it is.
4. Release it, then update the downstream pins, e.g. the Logos Blockchain node's `Cargo.toml`.

## Rapidsnark

Static desktop builds link the libraries from the releases of the
[Logos rapidsnark fork](https://github.com/logos-blockchain/logos-blockchain-rapidsnark).
They add the platforms and build options that iden3's releases lack.
For details, see its `README.md` and `CONTRIBUTING.md` on the `logos/<RAPIDSNARK_VERSION>` branch.

`crates/download_rapidsnark.sh` pins the version in two lines:

```sh
RAPIDSNARK_VERSION=v<x.y.z>                 # The iden3 version.
LOGOS_RAPIDSNARK_SUFFIX=logos.<n>[-rc.<n>]  # The Logos fork's release of it.
```

Together they are the fork's tag, `v<x.y.z>-logos.<n>[-rc.<n>]`.

To pin another release of the fork, run (requires `gh` and `jq`):

```bash
scripts/update_rapidsnark.sh <tag>
```

Or do it manually:

1. Check that `logos-nix` has the same `rev` in `flake.lock` and in the release's `flake.lock`.
   The Windows libraries must be linked with the MinGW that built them.
2. Set `LOGOS_RAPIDSNARK_SUFFIX` in `crates/download_rapidsnark.sh`.
3. Replace the archive names and hashes in `crates/SHA256SUMS` with the release's.

CI checks that the archive names in `crates/SHA256SUMS` and the `logos-nix` in `flake.lock` match the pinned tag.
The build checks the hashes when it downloads the archives.

If an upstream sync changes `RAPIDSNARK_VERSION`, the fork needs a release for that version first.

## Releasing

Tags are `v<x.y.z>-logos.<n>` on `logos/v<x.y.z>`.
Release candidates add `-rc.<n>`.

Release tags are immutable: they can't be moved or deleted.
To fix a bad release, tag the next version.

### Requirements

- [GitHub CLI](https://cli.github.com)
- Write access to this repository
- [Signing key](https://docs.github.com/en/authentication/managing-commit-signature-verification) added to your GitHub
  account

### Release Steps

In the commands below, replace:

- `<version>` with the tag, e.g. `v1.2.3-logos.1`.
- `<branch>` with the release branch, e.g. `logos/v1.2.3`.

1. Check that CI passed on the branch's last commit (requires `gh`):

   ```bash
   git fetch origin
   COMMIT=$(git rev-parse origin/<branch>)
   gh run list --repo logos-blockchain/logos-blockchain-rust-rapidsnark --workflow build-and-test.yml \
     --commit "$COMMIT" --event push --json conclusion -q '.[0].conclusion'
   ```

   It prints `success` if CI passed.

   > [!NOTE]
   > Run step 2 in the same shell, so it tags the `COMMIT` that CI checked.

2. Tag that commit and push the tag:

   ```bash
   git tag -s -m "Logos Blockchain Rust Rapidsnark <version>" <version> "$COMMIT"
   git push origin <version>
   ```

Push one tag at a time. `git push --tags` also pushes upstream's tags.
