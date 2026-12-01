#!/usr/bin/env sh

FILE="../target/debug/Year2026"
cargo build --bin Year2026
$FILE --day 1 --part 1