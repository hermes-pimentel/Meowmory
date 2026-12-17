<script lang="ts">
  let { checked, label, onchange, disabled = false }: { checked: boolean; label: string; onchange: (v: boolean) => void; disabled?: boolean } =
    $props();
</script>

<button type="button" role="switch" aria-checked={checked} aria-label={label} {disabled} onclick={() => onchange(!checked)}>
  <span class="knob"></span>
</button>

<style>
  button {
    position: relative;
    width: 40px;
    height: 20px;
    flex: none;
    border-radius: 10px;
    border: 1px solid var(--ink-2);
    background: var(--control);
    transition: background-color var(--dur-fast) var(--ease), border-color var(--dur-fast) var(--ease);
  }
  .knob {
    position: absolute;
    top: 50%;
    left: 4px;
    width: 12px;
    height: 12px;
    margin-top: -6px;
    border-radius: 50%;
    background: var(--ink-2);
    transition: left var(--dur) var(--ease), transform var(--dur-fast) var(--ease), background-color var(--dur-fast) var(--ease);
  }
  button:hover:not(:disabled) .knob {
    transform: scale(1.17);
  }
  button[aria-checked='true'] {
    background: var(--accent);
    border-color: var(--accent);
  }
  button[aria-checked='true']:hover:not(:disabled) {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }
  button[aria-checked='true'] .knob {
    left: 22px;
    background: var(--on-accent);
  }
  button:disabled {
    opacity: 0.45;
  }
</style>
