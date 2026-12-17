<script lang="ts">
  import Button from '../components/Button.svelte';
  import Glyph from '../components/Glyph.svelte';
  import IconButton from '../components/IconButton.svelte';
  import { api } from '../lib/api';
  import { t } from '../lib/copy';
  import { formatBytes, fullDate, kindLabel, langLabel, linkParts } from '../lib/format';
  import { icons } from '../lib/icons';
  import type { ClipContent, ClipView } from '../lib/types';

  interface Props {
    clip: ClipView | null;
    copied: boolean;
    armed: boolean;
    oncopy: () => void;
    ondelete: () => void;
  }

  let { clip, copied, armed, oncopy, ondelete }: Props = $props();

  let content = $state<ClipContent | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    const id = clip?.id;
    content = null;
    error = null;
    if (!id) return;
    let alive = true;
    api
      .clipContent(id)
      .then((c) => {
        if (alive) content = c;
      })
      .catch((e) => {
        if (alive) error = String(e);
      });
    return () => {
      alive = false;
    };
  });

  const numbers = $derived(content?.text ? content.text.split('\n').map((_, i) => i + 1).join('\n') : '');
  const link = $derived(clip?.kind === 'link' && content?.text ? linkParts(content.text) : null);
</script>

<aside class="detail">
  {#if !clip}
    <p class="none">{t.detail.none}</p>
  {:else}
    <header>
      <Glyph {clip} size={40} />
      <div class="heading">
        <span class="kind">{kindLabel(clip.kind)}{clip.lang ? ` · ${langLabel(clip.lang)}` : ''}</span>
        <span class="when">{fullDate(clip.capturedAt)}</span>
      </div>
    </header>

    <div class="content">
      {#if error}
        <p class="note">{error}</p>
      {:else if content && clip.kind === 'image' && content.imagePath}
        <figure>
          <img src={api.fileUrl(content.imagePath)} alt={t.row.image(clip.image?.width ?? 0, clip.image?.height ?? 0)} />
          {#if clip.image}
            <figcaption>{t.detail.imageInfo(clip.image.width, clip.image.height, formatBytes(clip.image.bytes))}</figcaption>
          {/if}
        </figure>
      {:else if content && clip.kind === 'code'}
        <div class="code"><pre class="gutter" aria-hidden="true">{numbers}</pre><pre class="selectable">{content.text}</pre></div>
      {:else if content && link}
        <div class="link">
          <span class="host">{link.host}</span>
          <span class="url selectable">{content.text}</span>
        </div>
      {:else if content}
        <pre class="text selectable">{content.text}</pre>
      {/if}
    </div>

    <footer>
      <Button variant="accent" onclick={oncopy}>{copied ? t.detail.copied : t.detail.copy}</Button>
      {#if clip.kind === 'link' && content?.text}
        <Button onclick={() => api.openLink(content?.text ?? '')}>{@html icons.open}{t.detail.openLink}</Button>
      {:else if !clip.recent}
        <Button onclick={() => clip && api.revealClip(clip.id)}>{@html icons.folderOpen}{t.detail.reveal}</Button>
      {/if}
      <span class="spacer"></span>
      {#if clip.recent}<span class="where">{t.detail.inRecent}</span>{/if}
      {#if armed}
        <Button onclick={ondelete}>{t.detail.confirmDelete}</Button>
      {:else}
        <IconButton icon={icons.del} label={t.detail.delete} onclick={ondelete} />
      {/if}
    </footer>
  {/if}
</aside>

<style>
  .detail {
    min-width: 0;
    min-height: 0;
    display: grid;
    grid-template-rows: 72px minmax(0, 1fr) 64px;
    border-left: 1px solid var(--stroke);
  }
  .none {
    grid-row: 1 / -1;
    margin: 0;
    padding: 20px;
    font: var(--t-body);
    color: var(--ink-2);
  }
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 20px;
    border-bottom: 1px solid var(--stroke);
  }
  .heading {
    display: grid;
    min-width: 0;
  }
  .kind {
    font: var(--t-body-strong);
  }
  .when {
    font: var(--t-caption);
    color: var(--ink-2);
  }
  .content {
    min-height: 0;
    overflow: auto;
    padding: 16px 20px;
  }
  pre {
    margin: 0;
  }
  .text {
    font: var(--t-body);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .code {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 14px;
    font: var(--t-mono);
  }
  .code pre {
    font: inherit;
    white-space: pre;
  }
  .gutter {
    color: var(--ink-3);
    text-align: right;
    user-select: none;
  }
  .link {
    display: grid;
    gap: 6px;
  }
  .host {
    font: var(--t-subtitle);
  }
  .url {
    font: var(--t-body);
    color: var(--ink-2);
    overflow-wrap: anywhere;
  }
  figure {
    margin: 0;
    display: grid;
    gap: 8px;
  }
  img {
    max-width: 100%;
    max-height: 52vh;
    justify-self: start;
    object-fit: contain;
    border-radius: var(--r-control);
    outline: 1px solid var(--stroke);
    background: var(--tile);
  }
  figcaption,
  .where {
    font: var(--t-caption);
    color: var(--ink-2);
  }
  .note {
    margin: 0;
    font: var(--t-body);
    color: var(--ink-2);
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px 0 20px;
    border-top: 1px solid var(--stroke);
  }
  .spacer {
    flex: 1;
  }
</style>
