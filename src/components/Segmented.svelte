<script lang="ts" generics="T extends string">
  let { value, options, label, onchange }: { value: T; options: { value: T; label: string }[]; label: string; onchange: (v: T) => void } =
    $props();
</script>

<div class="segmented" role="radiogroup" aria-label={label}>
  {#each options as o (o.value)}
    <button type="button" role="radio" aria-checked={o.value === value} onclick={() => onchange(o.value)}>{o.label}</button>
  {/each}
</div>

<style>
  .segmented {
    display: inline-flex;
    gap: 2px;
    padding: 2px;
    border-radius: var(--r-tile);
    border: 1px solid var(--stroke-control);
    background: var(--fill-hover);
  }
  button {
    position: relative;
    height: 28px;
    padding: 0 12px;
    border-radius: var(--r-control);
    font: var(--t-body);
    color: var(--ink-2);
    white-space: nowrap;
    transition: background-color var(--dur-fast) var(--ease), color var(--dur-fast) var(--ease);
  }
  button:hover {
    color: var(--ink-1);
  }
  button[aria-checked='true'] {
    background: var(--control-solid);
    color: var(--ink-1);
    outline: 1px solid var(--stroke-control);
    outline-offset: -1px;
  }
  button[aria-checked='true']::after {
    content: '';
    position: absolute;
    left: 50%;
    bottom: 2px;
    width: 16px;
    height: 3px;
    margin-left: -8px;
    border-radius: 2px;
    background: var(--accent);
  }
</style>
