#!/bin/sh
# -*- coding: utf-8 -*-

basedir="$(dirname "$(realpath "$0")")"

info()
{
    echo "--- $*"
}

error()
{
    echo "=== ERROR: $*" >&2
}

warning()
{
    echo "=== WARNING: $*" >&2
}

die()
{
    error "$*"
    exit 1
}

[ -f "$basedir/Cargo.toml" ] ||\
    die "basedir sanity check failed"

cd "$basedir" || die "cd basedir failed."
cargo build || die "Cargo build (debug) failed."
cargo test || die "Cargo test failed."
cargo auditable build --release || die "Cargo build (release) failed."
cargo audit --deny warnings bin \
    target/release/cms-backd \
    target/release/cms-cgi \
    target/release/cms-fsd \
    target/release/cms-postd \
    target/release/cms-postd-python \
    || die "Cargo audit failed."

# vim: ts=4 sw=4 expandtab
