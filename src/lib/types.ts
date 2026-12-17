// Espelho dos tipos do núcleo. Mudou lá, muda aqui no mesmo commit.
export type Kind = 'text' | 'link' | 'code' | 'image';

export interface ImageMeta {
  width: number;
  height: number;
  bytes: number;
}

export interface ClipView {
  id: string;
  kind: Kind;
  capturedAt: string;
  preview: string;
  lang: string | null;
  chars: number;
  lines: number;
  image: ImageMeta | null;
  thumb: string | null;
  file: string | null;
  recent: boolean;
}

export interface Counts {
  all: number;
  text: number;
  link: number;
  code: number;
  image: number;
}

export interface HistoryPage {
  items: ClipView[];
  total: number;
  counts: Counts;
  loading: boolean;
}

export interface ClipContent {
  text: string | null;
  imagePath: string | null;
}

export interface Limits {
  maxItems: number | null;
  maxDays: number | null;
  maxMb: number | null;
}

export type HotkeyPreset = 'win-alt-v' | 'ctrl-alt-v' | 'ctrl-shift-v' | 'alt-shift-v';
export type ThemePref = 'system' | 'light' | 'dark';

export interface Settings {
  hotkey: HotkeyPreset;
  limits: Limits;
  captureImages: boolean;
  paused: boolean;
  theme: ThemePref;
  autostart: boolean;
  language: 'en' | 'pt';
}

export interface SettingsView {
  settings: Settings;
  archiveDir: string;
  hotkeyOk: boolean;
  version: string;
}

export interface PrunePreview {
  count: number;
  bytes: number;
}
