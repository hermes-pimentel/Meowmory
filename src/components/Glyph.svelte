<script lang="ts">
  import { api } from '../lib/api';
  import { linkParts } from '../lib/format';
  import type { ClipView } from '../lib/types';

  let { clip, size = 32 }: { clip: ClipView; size?: number } = $props();
  const letter = $derived(clip.kind === 'link' ? (linkParts(clip.preview).host.charAt(0) || '·').toUpperCase() : '');
</script>

<span class="glyph" data-kind={clip.kind} style:--size="{size}px" aria-hidden="true">
  {#if clip.kind === 'image' && clip.thumb}
    <img src={api.fileUrl(clip.thumb)} alt="" decoding="async" />
  {:else if clip.kind === 'link'}
    {letter}
  {:else if clip.kind === 'code'}
    {'{ }'}
  {:else if clip.kind === 'image'}
    ▣
  {:else}
    ¶
  {/if}
</span>

<style>
  .glyph {
    width: var(--size);
    height: var(--size);
    flex: none;
    display: grid;
    place-items: center;
    overflow: hidden;
    border-radius: var(--r-tile);
    background: var(--tile);
    outline: 1px solid var(--stroke);
    outline-offset: -1px;
    color: var(--kind-text);
    font: 600 15px/1 var(--font-display);
  }
  .glyph[data-kind='link'] {
    color: var(--kind-link);
  }
  .glyph[data-kind='code'] {
    color: var(--kind-code);
    font: 600 12px/1 var(--font-mono);
    letter-spacing: -0.04em;
  }
  .glyph[data-kind='image'] {
    color: var(--kind-image);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
