# Re-score owner-mods runs: prints per-window p99 (window 1 = join) from check-run annotations. Usage: bash tools/ci/rescore_annotations.sh <run-id>...
for R in "$@"; do
  J=$(gh run view $R --repo Game-Nation/horasio --json jobs --jq '.jobs[0].databaseId' 2>/dev/null)
  L=$(gh api repos/Game-Nation/horasio/check-runs/$J/annotations --jq '.[].message' 2>/dev/null | grep -oE 'window_ticks=600 p50_ms=[0-9.]+ p99_ms=[0-9.]+' | sed 's/.*p99_ms=//' | tr '\n' ' ')
  echo "$R | $L" 
done
