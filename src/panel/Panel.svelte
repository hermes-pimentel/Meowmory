<script lang="ts">
  import { onMount } from 'svelte';
  import ClipRow from '../components/ClipRow.svelte';
  import IconButton from '../components/IconButton.svelte';
  import Keycap from '../components/Keycap.svelte';
  import Mark from '../components/Mark.svelte';
  import { api } from '../lib/api';
  import { t } from '../lib/copy';
  import { icons } from '../lib/icons';
  import { digitIndex, moveSelection } from '../lib/keys';
  import type { ClipView } from '../lib/types';

  let items = $state<ClipView[]>([]);
  let selected = $state(0);
  let copiedId = $state<string | null>(null);
  let paused = $state(false);
  let now = $state(new Date());
  let list = $state<HTMLOListElement>();

  async function refresh() {
    items = await api.listRecent();
    now = new Date();
    selected = Math.min(selected, Math.max(0, items.length - 1));
  }

  async function pick(i: number) {
    const clip = items[i];
    if (!clip || copiedId) return;
    selected = i;
    copiedId = clip.id;
    try {
      await api.copyClip(clip.id);
      // "Copiado" fica visível um instante antes de o painel sumir.
      setTimeout(() => {
        void api.hidePanel();
        copiedId = null;
      }, 260);
    } catch {
      copiedId = null;
    }
  }

  async function remove(i: number) {
    const clip = items[i];
    if (!clip) return;
    await api.deleteClip(clip.id);
    await refresh();
  }

  function onkeydown(e: KeyboardEvent) {
    const digit = digitIndex(e.key);
    if (e.key === 'Escape') {
      e.preventDefault();
      void api.hidePanel();
    } else if (e.key === 'Enter') {
      e.preventDefault();
      void pick(selected);
    } else if (e.key === 'Delete') {
      e.preventDefault();
      void remove(selected);
    } else if (digit !== null && !e.ctrlKey && !e.altKey && !e.metaKey) {
      e.preventDefault();
      void pick(digit);
    } else {
      const next = moveSelection(selected, e.key, items.length);
      if (next !== selected) {
        e.preventDefault();
        selected = next;
        list?.children[next]?.scrollIntoView({ block: 'nearest' });
      }
    }
  }

  onMount(() => {
    void refresh();
    void api.getSettings().then((s) => (paused = s.settings.paused));
    const offs = [
      api.onChanged(refresh),
      api.onPanelShown(() => {
        selected = 0;
        copiedId = null;
        void refresh();
      }),
      api.onSettings((s) => (paused = s.settings.paused)),
    ];
    return () => offs.forEach((p) => void p.then((off) => off()));
  });
</script>

<svelte:window {onkeydown} />

<div class="panel">
  <header>
    <Mark size={16} />
    <span class="wordmark">{t.appName}</span>
    {#if paused}<span class="state">{t.panel.paused}</span>{/if}
    <span class="spacer"></span>
    <IconButton
      icon={paused ? icons.play : icons.pause}
      label={paused ? t.panel.resume : t.panel.pause}
      active={paused}
      onclick={() => api.setPaused(!paused)}
    />
    <IconButton icon={icons.arrowMaximize} label={t.panel.openFull} onclick={() => api.openMain()} />
  </header>

  {#if items.length === 0}
    <div class="empty">
      <p>{t.panel.empty}</p>
      <p class="hint">{t.panel.emptyHint}</p>
    </div>
  {:else}
    <ol class="list" bind:this={list}>
      {#each items as clip, i (clip.id)}
        <li>
          <ClipRow
            {clip}
            {now}
            variant="panel"
            index={i}
            selected={i === selected}
            copied={clip.id === copiedId}
            onpick={() => pick(i)}
            onhover={() => (selected = i)}
          />
        </li>
      {/each}
    </ol>
  {/if}

  <footer>
    <span class="hint-group"><Keycap label="↑" /><Keycap label="↓" /> {t.panel.hintNav}</span>
    <span class="hint-group"><Keycap label="Enter" /> {t.panel.hintCopy}</span>
    <span class="hint-group"><Keycap label="Del" /> {t.panel.hintDelete}</span>
  </footer>
</div>

<style>
  .panel {
    height: 100vh;
    display: grid;
    grid-template-rows: 44px minmax(0, 1fr) 36px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 6px 0 14px;
    border-bottom: 1px solid var(--stroke);
  }
  .wordmark {
    font: 600 14px/20px var(--font-display);
  }
  .state {
    font: 600 12px/16px var(--font-ui);
    color: var(--accent);
  }
  .spacer {
    flex: 1;
  }
  .list {
    margin: 0;
    padding: 4px 6px;
    list-style: none;
    overflow-y: auto;
  }
  .empty {
    padding: 20px;
  }
  .empty p {
    margin: 0;
    font: var(--t-body);
  }
  .empty .hint {
    margin-top: 4px;
    color: var(--ink-2);
  }
  footer {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 0 14px;
    border-top: 1px solid var(--stroke);
    font: var(--t-caption);
    color: var(--ink-3);
  }
  .hint-group {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
</style>
