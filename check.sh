cargo fmt --all -- --check
cargo clippy --locked --lib --target wasm32-unknown-unknown --features hydrate -- -D warnings
cargo clippy --locked --features ssg -- -D warnings