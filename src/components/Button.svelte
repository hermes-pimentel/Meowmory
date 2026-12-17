<script lang="ts">
  import type { Snippet } from 'svelte';

  let {
    variant = 'standard',
    onclick,
    disabled = false,
    children,
  }: { variant?: 'accent' | 'standard'; onclick: () => void; disabled?: boolean; children: Snippet } = $props();
</script>

<button type="button" class={variant} {disabled} onclick={() => onclick()}>{@render children()}</button>

<style>
  button {
    height: 32px;
    min-width: 96px;
    padding: 0 16px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    border-radius: var(--r-control);
    border: 1px solid var(--stroke-control);
    border-bottom-color: var(--stroke-control-bottom);
    background: var(--control);
    color: var(--ink-1);
    font: var(--t-body);
    transition: background-color var(--dur-fast) var(--ease);
  }
  button:hover {
    background: var(--control-hover);
  }
  button:active {
    color: var(--ink-2);
  }
  .accent {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
    border-color: rgb(255 255 255 / 0.08);
    border-bottom-color: rgb(0 0 0 / 0.4);
  }
  .accent:hover {
    background: var(--accent-hover);
  }
  .accent:active {
    background: var(--accent-press);
    color: var(--on-accent);
  }
  button:disabled {
    opacity: 0.45;
  }
  button :global(svg) {
    width: 16px;
    height: 16px;
  }
</style>
