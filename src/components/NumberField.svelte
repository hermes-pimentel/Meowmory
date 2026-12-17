<script lang="ts">
  let {
    value,
    min,
    max,
    label,
    disabled = false,
    onchange,
  }: { value: number; min: number; max: number; label: string; disabled?: boolean; onchange: (v: number) => void } = $props();

  // Confirma ao sair do campo ou com Enter (evento `change`), não a cada tecla.
  function commit(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const n = Math.round(Number(input.value));
    const next = Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : value;
    input.value = String(next);
    if (next !== value) onchange(next);
  }
</script>

<input type="number" class="num" {min} {max} {disabled} value={value} aria-label={label} onchange={commit} />

<style>
  input {
    width: 88px;
    height: 32px;
    padding: 0 10px;
    text-align: right;
    border-radius: var(--r-control);
    border: 1px solid var(--stroke-control);
    border-bottom-color: var(--stroke-control-bottom);
    background: var(--control);
    color: var(--ink-1);
    font: var(--t-body);
    appearance: textfield;
  }
  input::-webkit-inner-spin-button,
  input::-webkit-outer-spin-button {
    appearance: none;
    margin: 0;
  }
  input:focus {
    outline: none;
    background: var(--control-solid);
    border-bottom: 2px solid var(--accent);
  }
  input:disabled {
    opacity: 0.45;
  }
</style>
