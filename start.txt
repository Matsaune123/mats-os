@echo off
echo --- Sjekker om wasm-pack er installert ---
where wasm-pack
if errorlevel 1 (
    echo FEIL: wasm-pack er ikke funnet i PATH.
    echo Kjør 'cargo install wasm-pack' først.
    pause
    exit /b
)

echo --- Bygger Wasm-frontend ---
call wasm-pack build --target web --out-dir public/pkg
if errorlevel 1 (
    echo FEIL: Wasm-build feilet!
    pause
    exit /b
)

echo --- Starter server ---
cargo run --release --features backend --bin mats_os_server
