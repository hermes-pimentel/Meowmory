<script lang="ts">
  let { label, accent = false }: { label: string; accent?: boolean } = $props();
</script>

<kbd class:accent>{label}</kbd>

<style>
  kbd {
    display: inline-grid;
    place-items: center;
    min-width: 20px;
    height: 20px;
    padding: 0 5px;
    border: 1px solid var(--stroke);
    border-bottom-width: 2px;
    border-radius: var(--r-control);
    background: var(--control);
    color: var(--ink-3);
    font: 600 11px/1 var(--font-ui);
    font-variant-numeric: tabular-nums;
  }
  kbd.accent {
    color: var(--accent);
  }
</style>
