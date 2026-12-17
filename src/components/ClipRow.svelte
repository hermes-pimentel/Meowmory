<script lang="ts">
  import { t } from '../lib/copy';
  import { firstLine, linkParts, metaLine } from '../lib/format';
  import type { ClipView } from '../lib/types';
  import Glyph from './Glyph.svelte';
  import Keycap from './Keycap.svelte';

  interface Props {
    clip: ClipView;
    now: Date;
    variant: 'panel' | 'list';
    index?: number;
    selected?: boolean;
    copied?: boolean;
    onpick?: () => void;
    onhover?: () => void;
  }

  let { clip, now, variant, index = -1, selected = false, copied = false, onpick, onhover }: Props = $props();
  const link = $derived(clip.kind === 'link' ? linkParts(clip.preview) : null);
  const meta = $derived(metaLine(clip, now));
</script>

<button
  type="button"
  class="row"
  class:selected
  class:copied
  data-variant={variant}
  tabindex="-1"
  aria-current={selected}
  onclick={() => onpick?.()}
  onmouseenter={() => onhover?.()}
>
  <Glyph {clip} size={variant === 'panel' ? 32 : 36} />
  <span class="body">
    {#if link}
      <span class="title"><span class="host">{link.host}</span><span class="rest">{link.rest}</span></span>
    {:else if clip.kind === 'image' && clip.image}
      <span class="title">{t.row.image(clip.image.width, clip.image.height)}</span>
    {:else}
      <span class="title" class:mono={clip.kind === 'code'}>{firstLine(clip.preview)}</span>
    {/if}
    <span class="meta">{copied ? t.row.copied : meta}</span>
  </span>
  {#if index >= 0 && index < 10}
    <Keycap label={String((index + 1) % 10)} accent={selected} />
  {/if}
</button>

<style>
  .row {
    width: 100%;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    column-gap: 12px;
    padding: 8px 10px;
    border-radius: var(--r-control);
    transition: background-color var(--dur-fast) var(--ease);
  }
  .row[data-variant='panel'] {
    min-height: 52px;
  }
  .row[data-variant='list'] {
    min-height: 56px;
    padding: 8px 12px;
  }
  .row:hover {
    background: var(--fill-hover);
  }
  .row.selected {
    background: var(--fill-selected);
  }
  .row.copied {
    background: var(--accent-tint);
  }
  .body {
    display: grid;
    row-gap: 2px;
    min-width: 0;
  }
  .title,
  .meta {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .title {
    font: var(--t-body);
    color: var(--ink-1);
  }
  .title.mono {
    font: var(--t-mono);
  }
  .host {
    font-weight: 600;
  }
  .rest {
    color: var(--ink-2);
  }
  .meta {
    font: var(--t-caption);
    color: var(--ink-2);
    font-variant-numeric: tabular-nums;
  }
  .copied .meta {
    color: var(--accent);
    font-weight: 600;
  }
</style>
