# Security Policy

This repository is Logos' fork of [zkmopro/rust-rapidsnark](https://github.com/zkmopro/rust-rapidsnark), the Rust
wrapper around [rapidsnark](https://github.com/iden3/rapidsnark) that Logos Blockchain uses to make Groth16 proofs.

## Supported Versions

This fork isn't published to crates.io. Use it as a git dependency pinned to a [tag](https://github.com/logos-blockchain/logos-blockchain-rust-rapidsnark/tags).
Always pin the tag's commit hash, not the tag name, to avoid tag hijacking.
We recommend using the most recent tag.

## Which Builds Get rapidsnark Fixes

The wrapper links prebuilt rapidsnark libraries, which it downloads at build time and checks against pinned SHA-256
checksums.

- `static-rapidsnark` builds for Linux, macOS and Windows link the libraries of the
  [Logos rapidsnark fork](https://github.com/logos-blockchain/logos-blockchain-rapidsnark).
  They get the fork's security fixes once this repository pins a release that has them.
  Logos Blockchain builds this way.
- All other builds, meaning shared-library builds and every iOS and Android build, link
  [iden3/rapidsnark](https://github.com/iden3/rapidsnark)'s releases.
  They only get the fixes that iden3 releases.

To link rapidsnark libraries you built yourself, set `RAPIDSNARK_LIB_DIR`
(see [Build configuration](./README.md#build-configuration)).

## Reporting a Vulnerability

If you believe you have found a security vulnerability in this repository, please **do not** report it through a
public GitHub issue, pull request, or Discord message.

Instead, report it privately by email to [**security@status.im**](mailto:security@status.im).
Report vulnerabilities in rapidsnark itself the same way.

Please include enough detail for us to reproduce and assess the issue, for example:

- a description of the vulnerability and its potential impact
- the affected component, branch, commit, or tag
- steps to reproduce, along with any proof-of-concept code, inputs (such as a zkey or witness), or logs

We will get back to you once we have looked into your report.
If the vulnerability is also in zkmopro/rust-rapidsnark or iden3/rapidsnark, we will coordinate its disclosure with
them.

This project is under active development.
We do not currently maintain a list of supported versions, nor do we commit to response or remediation timelines.

## Encrypting Your Report

Encrypting your report is optional, but encouraged if it contains sensitive details.
Use the PGP key in the [Logos Blockchain security policy](https://github.com/logos-blockchain/logos-blockchain/blob/master/SECURITY.md#encrypting-your-report),
and send the encrypted message to the same address.
