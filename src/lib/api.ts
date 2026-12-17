import type { ClipContent, ClipView, HistoryPage, Kind, Limits, PrunePreview, Settings, SettingsView } from './types';

export interface HistoryQuery {
  kind: Kind | null;
  query: string;
  offset: number;
  limit: number;
}

type Off = () => void;

export interface Api {
  listRecent(): Promise<ClipView[]>;
  listHistory(q: HistoryQuery): Promise<HistoryPage>;
  clipContent(id: string): Promise<ClipContent>;
  copyClip(id: string): Promise<void>;
  deleteClip(id: string): Promise<void>;
  getSettings(): Promise<SettingsView>;
  setSettings(settings: Settings): Promise<SettingsView>;
  previewPrune(limits: Limits): Promise<PrunePreview>;
  openArchiveDir(): Promise<void>;
  revealClip(id: string): Promise<void>;
  openLink(url: string): Promise<void>;
  hidePanel(): Promise<void>;
  openMain(): Promise<void>;
  setPaused(paused: boolean): Promise<void>;
  onChanged(cb: () => void): Promise<Off>;
  onPanelShown(cb: () => void): Promise<Off>;
  onSettings(cb: (s: SettingsView) => void): Promise<Off>;
  /** Caminho local → URL que o WebView consegue exibir. */
  fileUrl(path: string): string;
}

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

async function tauriApi(): Promise<Api> {
  const { invoke, convertFileSrc } = await import('@tauri-apps/api/core');
  const { listen } = await import('@tauri-apps/api/event');
  const on = <T>(name: string, cb: (payload: T) => void): Promise<Off> => listen<T>(name, (e) => cb(e.payload));
  return {
    listRecent: () => invoke('list_recent'),
    listHistory: (q) => invoke('list_history', { kind: q.kind, query: q.query, offset: q.offset, limit: q.limit }),
    clipContent: (id) => invoke('clip_content', { id }),
    copyClip: (id) => invoke('copy_clip', { id }),
    deleteClip: (id) => invoke('delete_clip', { id }),
    getSettings: () => invoke('get_settings'),
    setSettings: (settings) => invoke('set_settings', { settings }),
    previewPrune: (limits) => invoke('preview_prune', { limits }),
    openArchiveDir: () => invoke('open_archive_dir'),
    revealClip: (id) => invoke('reveal_clip', { id }),
    openLink: (url) => invoke('open_link', { url }),
    hidePanel: () => invoke('hide_panel'),
    openMain: () => invoke('open_main'),
    setPaused: (paused) => invoke('set_paused', { paused }),
    onChanged: (cb) => on('meowmory://changed', () => cb()),
    onPanelShown: (cb) => on('meowmory://panel-shown', () => cb()),
    onSettings: (cb) => on<SettingsView>('meowmory://settings', cb),
    fileUrl: (path) => convertFileSrc(path),
  };
}

export const api: Api = isTauri ? await tauriApi() : (await import('./mock')).mockApi();
