<script lang="ts">
  import ClipRow from '../components/ClipRow.svelte';
  import { t } from '../lib/copy';
  import { formatCount, groupByDay } from '../lib/format';
  import { icons } from '../lib/icons';
  import type { ClipView, HotkeyPreset } from '../lib/types';
  import type { Section } from './section';

  interface Props {
    items: ClipView[];
    total: number;
    loading: boolean;
    now: Date;
    section: Section;
    hotkey: HotkeyPreset;
    selectedId: string | null;
    copiedId: string | null;
    query?: string;
    search?: HTMLInputElement;
    onselect: (id: string) => void;
    oncopy: (id: string) => void;
    onmore: () => void;
  }

  let {
    items,
    total,
    loading,
    now,
    section,
    hotkey,
    selectedId,
    copiedId,
    query = $bindable(''),
    search = $bindable(),
    onselect,
    oncopy,
    onmore,
  }: Props = $props();

  let scroller = $state<HTMLDivElement>();
  let sentinel = $state<HTMLDivElement>();
  const groups = $derived(groupByDay(items, now));
  const emptyText = $derived(
    query.trim()
      ? t.history.emptySearch(query.trim())
      : section === 'all'
        ? t.history.emptyAll.replace('Win + Alt + V', t.hotkeys[hotkey])
        : t.history.emptyKind,
  );

  // A linha escolhida pelo teclado fica sempre à vista.
  $effect(() => {
    const id = selectedId;
    if (id && scroller) scroller.querySelector(`[data-id="${CSS.escape(id)}"]`)?.scrollIntoView({ block: 'nearest' });
  });

  // Fim da lista apareceu: pede a próxima página.
  $effect(() => {
    if (!sentinel || !scroller) return;
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting) && items.length < total) onmore();
      },
      { root: scroller, rootMargin: '200px' },
    );
    io.observe(sentinel);
    return () => io.disconnect();
  });
</script>

<section class="history">
  <div class="searchbar">
    <label class="search">
      <span class="icon">{@html icons.search}</span>
      <input bind:this={search} bind:value={query} type="search" placeholder={t.history.search} spellcheck="false" />
      <kbd>Ctrl+F</kbd>
    </label>
    <span class="count num">{t.history.count(total, formatCount(total))}</span>
  </div>

  <div class="scroller" bind:this={scroller}>
    {#if loading && items.length === 0}
      <p class="note">{t.history.loading}</p>
    {:else if items.length === 0}
      <p class="note">{emptyText}</p>
    {:else}
      {#each groups as g (g.label)}
        <h2>{g.label}</h2>
        <ol>
          {#each g.items as { clip } (clip.id)}
            <li data-id={clip.id} ondblclick={() => oncopy(clip.id)}>
              <ClipRow
                {clip}
                {now}
                variant="list"
                selected={clip.id === selectedId}
                copied={clip.id === copiedId}
                onpick={() => onselect(clip.id)}
              />
            </li>
          {/each}
        </ol>
      {/each}
      {#if loading}<p class="note">{t.history.loading}</p>{/if}
      <div class="sentinel" bind:this={sentinel}></div>
    {/if}
  </div>
</section>

<style>
  .history {
    min-width: 0;
    min-height: 0;
    display: grid;
    grid-template-rows: 56px minmax(0, 1fr);
  }
  .searchbar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
  }
  .search {
    flex: 1;
    height: 32px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px 0 10px;
    border-radius: var(--r-control);
    border: 1px solid var(--stroke-control);
    border-bottom-color: var(--stroke-control-bottom);
    background: var(--control);
  }
  .search:focus-within {
    background: var(--control-solid);
    border-bottom-color: var(--accent);
    box-shadow: inset 0 -1px 0 var(--accent);
  }
  .icon {
    display: grid;
    place-items: center;
    color: var(--ink-2);
  }
  .icon :global(svg) {
    width: 16px;
    height: 16px;
  }
  input {
    flex: 1;
    min-width: 0;
    height: 100%;
    border: 0;
    background: transparent;
    font: var(--t-body);
  }
  input:focus-visible {
    outline: none;
  }
  input::placeholder {
    color: var(--ink-3);
  }
  input::-webkit-search-cancel-button {
    appearance: none;
  }
  kbd {
    font: var(--t-caption);
    color: var(--ink-3);
  }
  .count {
    font: var(--t-caption);
    color: var(--ink-2);
    white-space: nowrap;
  }
  .scroller {
    min-height: 0;
    overflow-y: auto;
    padding: 0 8px 16px;
  }
  h2 {
    margin: 0;
    padding: 16px 12px 6px;
    font: 600 12px/16px var(--font-ui);
    color: var(--ink-2);
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .note {
    max-width: 52ch;
    margin: 0;
    padding: 16px 12px;
    font: var(--t-body);
    color: var(--ink-2);
  }
  .sentinel {
    height: 1px;
  }
</style>
