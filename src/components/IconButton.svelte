<script lang="ts">
  let { icon, label, onclick, active = false }: { icon: string; label: string; onclick: () => void; active?: boolean } =
    $props();
</script>

<button type="button" class:active title={label} aria-label={label} onclick={() => onclick()}>{@html icon}</button>

<style>
  button {
    width: 32px;
    height: 32px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: var(--r-control);
    color: var(--ink-1);
    transition: background-color var(--dur-fast) var(--ease);
  }
  button:hover {
    background: var(--fill-hover);
  }
  button:active {
    background: var(--fill-press);
  }
  button.active {
    color: var(--accent);
  }
  button :global(svg) {
    width: 16px;
    height: 16px;
  }
</style>
