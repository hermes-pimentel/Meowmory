<script lang="ts">
  import Button from '../components/Button.svelte';
  import NumberField from '../components/NumberField.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Toggle from '../components/Toggle.svelte';
  import { api } from '../lib/api';
  import { t } from '../lib/copy';
  import { formatBytes, formatCount } from '../lib/format';
  import type { HotkeyPreset, Limits, PrunePreview, Settings, SettingsView, ThemePref } from '../lib/types';

  let { view, onchange }: { view: SettingsView; onchange: (v: SettingsView) => void } = $props();

  const DEFAULTS: Record<keyof Limits, number> = { maxItems: 5000, maxDays: 90, maxMb: 1024 };
  let draft = $state<Limits | null>(null);
  let preview = $state<PrunePreview | null>(null);
  const s = $derived(view.settings);
  const limits = $derived(draft ?? s.limits);

  async function save(next: Settings) {
    onchange(await api.setSettings(next));
  }

  // Limite novo que apagaria recortes não vale até o usuário confirmar.
  async function changeLimits(next: Limits) {
    const p = await api.previewPrune(next);
    if (p.count === 0) {
      draft = null;
      preview = null;
      await save({ ...s, limits: next });
    } else {
      draft = next;
      preview = p;
    }
  }

  async function applyDraft() {
    if (!draft) return;
    const next = draft;
    draft = null;
    preview = null;
    await save({ ...s, limits: next });
  }

  function setLimit(key: keyof Limits, value: number | null) {
    void changeLimits({ ...limits, [key]: value });
  }

  const hotkeys = (Object.keys(t.hotkeys) as HotkeyPreset[]).map((value) => ({ value, label: t.hotkeys[value] }));
  const languages: { value: 'en' | 'pt'; label: string }[] = [
    { value: 'en', label: 'English' },
    { value: 'pt', label: 'Português' },
  ];
  const themes: { value: ThemePref; label: string }[] = [
    { value: 'system', label: t.settings.themeSystem },
    { value: 'light', label: t.settings.themeLight },
    { value: 'dark', label: t.settings.themeDark },
  ];
  const limitRows: { key: keyof Limits; label: string; unit: string; min: number; max: number }[] = [
    { key: 'maxItems', label: t.settings.maxItems, unit: t.settings.maxItemsUnit, min: 10, max: 1_000_000 },
    { key: 'maxDays', label: t.settings.maxDays, unit: t.settings.maxDaysUnit, min: 1, max: 3650 },
    { key: 'maxMb', label: t.settings.maxMb, unit: t.settings.maxMbUnit, min: 10, max: 1_000_000 },
  ];
</script>

<div class="settings">
  <h1>{t.settings.title}</h1>

  <h2>{t.settings.shortcutGroup}</h2>
  <div class="card">
    <div class="row">
      <div class="text">
        <span class="label">{t.settings.shortcutLabel}</span>
        <span class="help" class:warn={!view.hotkeyOk}>{view.hotkeyOk ? t.settings.shortcutHelp : t.settings.shortcutTaken}</span>
      </div>
      <Segmented label={t.settings.shortcutLabel} value={s.hotkey} options={hotkeys} onchange={(v) => save({ ...s, hotkey: v })} />
    </div>
  </div>

  <h2>{t.settings.archiveGroup}</h2>
  <div class="card">
    <div class="row">
      <div class="text">
        <span class="label">{t.settings.folderLabel}</span>
        <span class="help path selectable">{view.archiveDir}</span>
      </div>
      <Button onclick={() => api.openArchiveDir()}>{t.settings.openFolder}</Button>
    </div>
    {#each limitRows as r (r.key)}
      <div class="row">
        <span class="label">{r.label}</span>
        <div class="control">
          <NumberField
            label={r.label}
            value={limits[r.key] ?? DEFAULTS[r.key]}
            min={r.min}
            max={r.max}
            disabled={limits[r.key] === null}
            onchange={(v) => setLimit(r.key, v)}
          />
          <span class="unit">{r.unit}</span>
          <Toggle label={r.label} checked={limits[r.key] !== null} onchange={(on) => setLimit(r.key, on ? DEFAULTS[r.key] : null)} />
        </div>
      </div>
    {/each}
    {#if draft && preview}
      <div class="row">
        <span class="help warn">{t.settings.pruneWarn(formatCount(preview.count), formatBytes(preview.bytes))}</span>
        <div class="control">
          <Button
            onclick={() => {
              draft = null;
              preview = null;
            }}>{t.settings.cancel}</Button
          >
          <Button variant="accent" onclick={applyDraft}>{t.settings.apply}</Button>
        </div>
      </div>
    {/if}
  </div>

  <h2>{t.settings.captureGroup}</h2>
  <div class="card">
    <div class="row">
      <span class="label">{t.settings.captureImages}</span>
      <Toggle label={t.settings.captureImages} checked={s.captureImages} onchange={(v) => save({ ...s, captureImages: v })} />
    </div>
    <div class="row">
      <span class="label">{t.settings.pauseCapture}</span>
      <Toggle label={t.settings.pauseCapture} checked={s.paused} onchange={(v) => save({ ...s, paused: v })} />
    </div>
    <div class="row note">
      <span class="help">{t.settings.privacyNote}</span>
    </div>
  </div>

  <h2>{t.settings.systemGroup}</h2>
  <div class="card">
    <div class="row">
      <span class="label">{t.settings.autostart}</span>
      <Toggle label={t.settings.autostart} checked={s.autostart} onchange={(v) => save({ ...s, autostart: v })} />
    </div>
    <div class="row">
      <span class="label">{t.settings.theme}</span>
      <Segmented label={t.settings.theme} value={s.theme} options={themes} onchange={(v) => save({ ...s, theme: v })} />
    </div>
    <div class="row">
      <span class="label">{t.settings.language}</span>
      <Segmented label={t.settings.language} value={s.language} options={languages} onchange={(v) => save({ ...s, language: v })} />
    </div>
  </div>

  <p class="version">{t.settings.version(view.version)}</p>
</div>

<style>
  .settings {
    max-width: 760px;
    padding: 28px 36px 40px;
  }
  h1 {
    margin: 0 0 4px;
    font: var(--t-title);
  }
  h2 {
    margin: 24px 0 8px;
    font: var(--t-body-strong);
  }
  .card {
    border: 1px solid var(--stroke);
    border-radius: var(--r-tile);
    background: var(--card);
  }
  .row {
    min-height: 64px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 16px;
  }
  .row + .row {
    border-top: 1px solid var(--stroke);
  }
  .row.note {
    min-height: 0;
  }
  .text {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .label {
    font: var(--t-body);
  }
  .help {
    font: var(--t-caption);
    color: var(--ink-2);
  }
  .help.warn {
    color: var(--accent);
    font-weight: 600;
  }
  .path {
    overflow-wrap: anywhere;
  }
  .control {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .unit {
    min-width: 64px;
    font: var(--t-body);
    color: var(--ink-2);
  }
  .version {
    margin: 24px 0 0;
    font: var(--t-caption);
    color: var(--ink-3);
  }
</style>
