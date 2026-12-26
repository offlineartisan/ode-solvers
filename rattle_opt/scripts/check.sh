#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/prove.sh
scratch=${SCRATCH:-$HOME/scratch}
mkdir -p "$scratch"
work=$(mktemp -d "$scratch/stiffness-XXXXXX")
trap 'rm -rf "$work"' EXIT
for arm in base opt; do
    ref=HEAD
    if [[ $arm == opt ]]; then ref=${TOPIC:-perf/stiffness-norm}; fi
    mkdir "$work/$arm"
    git -C .. archive "$ref" Cargo.toml Cargo.lock examples tests src | tar -x -C "$work/$arm"
    cp scripts/count.rs "$work/$arm/examples/"
    (cd "$work/$arm"
     cargo fmt --all -- --check
     cargo test --locked -j2
     cargo build --release --locked -j2 --example count
     for solver in 5 8; do
        for freq in 1 1000; do
           target/release/examples/count 1024 "$freq" "$solver" >> "$work/$arm.txt"
        done
     done)
done
paste "$work/base.txt" "$work/opt.txt"
paste "$work/base.txt" "$work/opt.txt" | awk '("x" $3)!=("x" $6) || $1-$4!=(NR%2)*200 || $2-$5!=(NR%2)*1638400 {exit 1}'
