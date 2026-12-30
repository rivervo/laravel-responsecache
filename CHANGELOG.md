# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## 0.6.0 — 2026-12-30

- Requires laravel-rust 0.7 (`laravel-rust = "0.7"`), skipping 0.6. No code changes: the crate uses none of the APIs 0.6 or 0.7 changed. Applications on laravel-rust 0.5 keep using 0.5.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.7.0/docs/upgrade.md), through its 0.6 section.
- Dependency updates in the lockfile, including tokio 1.55.1, reqwest 0.13.6 and thiserror 2.0.27.

## 0.5.0 — 2026-12-24

- Requires laravel-rust 0.5 (`laravel-rust = "0.5"`). No code changes: the crate uses none of the APIs 0.5 changed. Applications on laravel-rust 0.4 keep using 0.4.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.5.0/docs/upgrade.md).
- Dependency updates in the lockfile, including tokio 1.55.0 and libc 0.2.192.

## 0.4.0 — 2026-12-17

- Requires laravel-rust 0.4 (`laravel-rust = "0.4"`). No code changes: the crate uses none of the APIs 0.4 changed; see the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.4.0/docs/upgrade.md) for the application side. Thanks @MElkmeshi, #2.
- Dependencies (lockfile): indexmap 2.15 (#1).

## 0.3.0 — 2026-12-09

- Requires laravel-rust 0.3 (unified database API without sqlx; CSRF token mismatches answer `403`). Applications on laravel-rust 0.2 stay on the previous release.

## 0.2.0 — 2026-12-04

- Requires laravel-rust 0.2. Its `laravel::db::migrations!` macro is now declared at module level (`laravel::db::migrations!(fn migrations = "...");`), so applications on laravel-rust 0.1 stay on the previous release.
- `sqlite`, `postgres` and `mysql` features that enable the matching Laravel database driver, like the other Rivervo packages: laravel-rust 0.2's database layer needs a driver to build, so the docs and the library on its own build with one of them.

## 0.1.0 — 2026-12-02

First release.
