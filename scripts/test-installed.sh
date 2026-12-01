#!/usr/bin/env bash
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
build_only=false
if [[ "${1:-}" == --build-only ]]; then
    build_only=true
    shift
    [[ $# == 0 ]] || { echo '--build-only takes no test filters' >&2; exit 2; }
fi
mkdir -p target/qualification
for variant in original candidate incompatible-settings; do
    case "$variant" in
        original) features=() ;;
        candidate) features=(--features maintenance-candidate) ;;
        incompatible-settings) features=(--features incompatible-settings-fixture) ;;
    esac
    cargo build --locked --release --target wasm32-unknown-unknown -p ic-wasm-store "${features[@]+"${features[@]}"}" --message-format=json-render-diagnostics > "target/qualification/$variant.jsonl"
    wasm=$(jq -sr '[.[] | select(.reason == "compiler-artifact" and .target.name == "ic_wasm_store") | .filenames[] | select(endswith(".wasm"))] | unique | if length == 1 then .[0] else error("expected Store Wasm") end' "target/qualification/$variant.jsonl")
    cp "$wasm" "target/qualification/$variant.wasm"
done
if [[ "$build_only" == true ]]; then exit 0; fi
export IC_WASM_STORE_WASM="${IC_WASM_STORE_WASM:-$root/target/qualification/original.wasm}"
export IC_WASM_STORE_CANDIDATE="$root/target/qualification/candidate.wasm"
export IC_WASM_STORE_INCOMPATIBLE_SETTINGS="$root/target/qualification/incompatible-settings.wasm"
command=(cargo test --locked --manifest-path qualification/Cargo.toml --test store -- "$@" --nocapture)
if [[ -n "${IC_TESTKIT_POCKET_IC_URL:-}" ]]; then
    "${command[@]}"
else
    launcher=$(bash scripts/testkit-launcher.sh check)
    bash scripts/run-server.sh "$launcher" "${IC_TESTKIT_SERVER_DIRECTORY:-$root/target/qualification/server-0.111.0}" \
        "${command[@]}"
fi
