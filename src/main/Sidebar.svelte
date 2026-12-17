<script lang="ts">
  import Mark from '../components/Mark.svelte';
  import { api } from '../lib/api';
  import { t } from '../lib/copy';
  import { formatCount } from '../lib/format';
  import { icons } from '../lib/icons';
  import type { Counts, Kind } from '../lib/types';
  import type { Section } from './section';

  let { section, counts, paused, onselect }: { section: Section; counts: Counts; paused: boolean; onselect: (s: Section) => void } =
    $props();

  const entries: { id: 'all' | Kind; label: string }[] = [
    { id: 'all', label: t.nav.all },
    { id: 'text', label: t.nav.text },
    { id: 'link', label: t.nav.link },
    { id: 'code', label: t.nav.code },
    { id: 'image', label: t.nav.image },
  ];
</script>

<nav>
  <div class="brand"><Mark size={18} /><span>{t.appName}</span></div>
  {#each entries as it (it.id)}
    <button type="button" class="item" aria-current={section === it.id} onclick={() => onselect(it.id)}>
      {#if it.id !== 'all'}<span class="dot" data-kind={it.id}></span>{/if}
      <span class="label">{it.label}</span>
      <span class="count num">{formatCount(counts[it.id])}</span>
    </button>
  {/each}
  <span class="spacer"></span>
  <button type="button" class="item" aria-current={section === 'settings'} onclick={() => onselect('settings')}>
    <span class="icon">{@html icons.settings}</span>
    <span class="label">{t.nav.settings}</span>
  </button>
  <button type="button" class="item" aria-current={section === 'about'} onclick={() => onselect('about')}>
    <span class="icon"><Mark size={16} /></span>
    <span class="label">{t.nav.about}</span>
  </button>
  <div class="status">
    <span class="dot state" class:paused></span>
    <span class="label">{paused ? t.status.paused : t.status.capturing}</span>
    <button type="button" class="link" onclick={() => api.setPaused(!paused)}>
      {paused ? t.status.resume : t.status.pause}
    </button>
  </div>
</nav>

<style>
  nav {
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 8px 12px;
  }
  .brand {
    height: 48px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    font: 600 16px/22px var(--font-display);
  }
  .item {
    position: relative;
    height: 36px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    border-radius: var(--r-control);
    transition: background-color var(--dur-fast) var(--ease);
  }
  .item:hover {
    background: var(--fill-hover);
  }
  .item[aria-current='true'] {
    background: var(--fill-selected);
  }
  .item[aria-current='true']::before {
    content: '';
    position: absolute;
    left: 0;
    top: 50%;
    width: 3px;
    height: 16px;
    margin-top: -8px;
    border-radius: 2px;
    background: var(--accent);
  }
  .label {
    flex: 1;
    font: var(--t-body);
  }
  .count {
    font: var(--t-caption);
    color: var(--ink-3);
  }
  .dot {
    width: 6px;
    height: 6px;
    flex: none;
    border-radius: 50%;
    background: var(--kind-text);
  }
  .dot[data-kind='link'] {
    background: var(--kind-link);
  }
  .dot[data-kind='code'] {
    background: var(--kind-code);
  }
  .dot[data-kind='image'] {
    background: var(--kind-image);
  }
  .icon {
    width: 16px;
    height: 16px;
    display: grid;
    place-items: center;
  }
  .icon :global(svg) {
    width: 16px;
    height: 16px;
  }
  .spacer {
    flex: 1;
  }
  .status {
    height: 40px;
    margin-top: 4px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 4px 0 10px;
    border-top: 1px solid var(--stroke);
  }
  .status .label {
    font: var(--t-caption);
    color: var(--ink-2);
  }
  .dot.state {
    background: var(--kind-image);
  }
  .dot.state.paused {
    background: var(--accent);
  }
  .link {
    padding: 4px 6px;
    border-radius: var(--r-control);
    font: 600 12px/16px var(--font-ui);
    color: var(--accent);
  }
  .link:hover {
    background: var(--fill-hover);
  }
</style>
