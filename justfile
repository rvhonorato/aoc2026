default:
    @just --list

run day:
    cargo run --release --bin day$(printf %02d {{ trim_start_match(day, '0') }})

test day:
    cargo test --bin day$(printf %02d {{ trim_start_match(day, '0') }})

check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test
