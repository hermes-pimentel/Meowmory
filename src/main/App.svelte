<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import { moveSelection } from '../lib/keys';
  import type { ClipView, Counts, SettingsView } from '../lib/types';
  import About from './About.svelte';
  import Detail from './Detail.svelte';
  import HistoryList from './HistoryList.svelte';
  import type { Section } from './section';
  import Settings from './Settings.svelte';
  import Sidebar from './Sidebar.svelte';

  const PAGE = 100;

  let section = $state<Section>('all');
  let query = $state('');
  let items = $state<ClipView[]>([]);
  let total = $state(0);
  let counts = $state<Counts>({ all: 0, text: 0, link: 0, code: 0, image: 0 });
  let loading = $state(true);
  let busy = false;
  let selectedId = $state<string | null>(null);
  let copiedId = $state<string | null>(null);
  let armedId = $state<string | null>(null);
  let settings = $state<SettingsView | null>(null);
  let now = $state(new Date());
  let search = $state<HTMLInputElement>();

  const selectedIndex = $derived(items.findIndex((c) => c.id === selectedId));
  const selected = $derived(selectedIndex >= 0 ? items[selectedIndex] : null);

  /** reset: 1ª página; more: próxima página; refresh: recarrega o que já está na tela. */
  async function load(mode: 'reset' | 'more' | 'refresh') {
    if (section === 'settings' || section === 'about' || (mode === 'more' && busy)) return;
    busy = true;
    try {
      const page = await api.listHistory({
        kind: section === 'all' ? null : section,
        query,
        offset: mode === 'more' ? items.length : 0,
        limit: mode === 'refresh' ? Math.max(PAGE, items.length) : PAGE,
      });
      items = mode === 'more' ? [...items, ...page.items] : page.items;
      total = page.total;
      counts = page.counts;
      loading = page.loading;
      now = new Date();
      if (!items.some((c) => c.id === selectedId)) selectedId = items[0]?.id ?? null;
    } finally {
      busy = false;
    }
  }

  // Seção ou busca mudou: recarrega, com 120 ms de folga entre teclas.
  $effect(() => {
    void section;
    void query;
    const timer = setTimeout(() => void load('reset'), 120);
    return () => clearTimeout(timer);
  });

  async function copy(id: string) {
    await api.copyClip(id);
    copiedId = id;
    setTimeout(() => {
      if (copiedId === id) copiedId = null;
    }, 1200);
  }

  /** Primeiro pedido arma a exclusão por 3 s; o segundo apaga. */
  async function askDelete(id: string) {
    if (armedId !== id) {
      armedId = id;
      setTimeout(() => {
        if (armedId === id) armedId = null;
      }, 3000);
      return;
    }
    armedId = null;
    const i = items.findIndex((c) => c.id === id);
    await api.deleteClip(id);
    items = items.filter((c) => c.id !== id);
    selectedId = items[Math.min(i, items.length - 1)]?.id ?? null;
  }

  function onkeydown(e: KeyboardEvent) {
    if (section === 'settings' || section === 'about') return;
    const typing = document.activeElement === search;
    if ((e.ctrlKey && e.key.toLowerCase() === 'f') || (e.key === '/' && !typing)) {
      e.preventDefault();
      search?.focus();
      search?.select();
      return;
    }
    if (e.key === 'Escape' && typing) {
      query = '';
      search?.blur();
      return;
    }
    if (e.key === 'Enter' && selected) {
      e.preventDefault();
      void copy(selected.id);
      return;
    }
    if (e.key === 'Delete' && selected && !typing) {
      e.preventDefault();
      void askDelete(selected.id);
      return;
    }
    if (typing && (e.key === 'Home' || e.key === 'End')) return;
    const next = moveSelection(Math.max(0, selectedIndex), e.key, items.length);
    if (next !== selectedIndex && items[next]) {
      e.preventDefault();
      selectedId = items[next].id;
    }
  }

  onMount(() => {
    void api.getSettings().then((s) => (settings = s));
    const offs = [api.onChanged(() => void load('refresh')), api.onSettings((s) => (settings = s))];
    const tick = setInterval(() => (now = new Date()), 30_000);
    return () => {
      clearInterval(tick);
      offs.forEach((p) => void p.then((off) => off()));
    };
  });
</script>

<svelte:window {onkeydown} />

<div class="app">
  <Sidebar {section} {counts} paused={settings?.settings.paused ?? false} onselect={(s) => (section = s)} />
  {#if section === 'about'}
    <main class="work single"><About /></main>
  {:else if section === 'settings'}
    <main class="work single">
      {#if settings}
        <Settings view={settings} onchange={(v) => (settings = v)} />
      {/if}
    </main>
  {:else}
    <main class="work">
      <HistoryList
        bind:query
        bind:search
        {items}
        {total}
        {loading}
        {now}
        {section}
        hotkey={settings?.settings.hotkey ?? 'win-alt-v'}
        {selectedId}
        {copiedId}
        onselect={(id) => (selectedId = id)}
        oncopy={copy}
        onmore={() => load('more')}
      />
      <Detail
        clip={selected}
        copied={selected !== null && copiedId === selected.id}
        armed={selected !== null && armedId === selected.id}
        oncopy={() => selected && copy(selected.id)}
        ondelete={() => selected && askDelete(selected.id)}
      />
    </main>
  {/if}
</div>

<style>
  .app {
    height: 100vh;
    display: grid;
    grid-template-columns: 232px minmax(0, 1fr);
  }
  .work {
    min-width: 0;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(360px, 1fr) 400px;
    background: var(--layer);
    border-top: 1px solid var(--stroke);
    border-left: 1px solid var(--stroke);
    border-top-left-radius: var(--r-layer);
  }
  .work.single {
    grid-template-columns: minmax(0, 1fr);
    overflow-y: auto;
  }
</style>
