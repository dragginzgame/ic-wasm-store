#!/usr/bin/env bash
# Root resolution must ignore both CDPATH output and alternate search roots.
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
fixture=$(mktemp -d)
trap 'rm -rf "$fixture"' EXIT
repo="$fixture/repo with spaces"
mkdir -p "$repo/scripts" "$fixture/bin" "$fixture/search/scripts"
cp "$root/scripts/test-installed.sh" "$repo/scripts/"
cat > "$fixture/bin/cargo" <<'STUB'
#!/usr/bin/env bash
[[ "$PWD" == "$EXPECTED_ROOT" ]] || exit 98
printf 'reached Cargo in expected repository\n'
exit 43
STUB
chmod +x "$fixture/bin/cargo"
export PATH="$fixture/bin:$PATH" EXPECTED_ROOT="$repo"
for search in . "$fixture/search:."; do
    status=0
    (cd "$repo" && CDPATH="$search" bash scripts/test-installed.sh invalid) > "$fixture/output" 2>&1 || status=$?
    [[ "$status" == 43 ]]
    rg -q '^reached Cargo in expected repository$' "$repo/target/qualification/original.jsonl"
done
printf 'path resolution: relative invocation, spaces, CDPATH output/search and exit statuses passed\n'
