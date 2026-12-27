LEPTOS_OUTPUT_NAME=web cargo leptos build --release
LEPTOS_OUTPUT_NAME=web cargo run --release --features ssg --bin prerender
echo running server
python3 serve.py