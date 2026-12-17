import type { ThemePref } from './types';

export interface Boot {
  view: 'panel' | 'main';
  material: 'mica' | 'acrylic' | 'solid';
  theme: ThemePref;
}

declare global {
  interface Window {
    __MEOWMORY__?: Partial<Boot>;
  }
}

/** No app, o núcleo injeta `window.__MEOWMORY__`; no navegador, vale a URL (`?view=panel&theme=dark`). */
export function boot(): Boot {
  const q = new URLSearchParams(location.search);
  const b = window.__MEOWMORY__ ?? {};
  const view = (q.get('view') ?? b.view) === 'panel' ? 'panel' : 'main';
  const theme = (q.get('theme') ?? b.theme ?? 'system') as ThemePref;
  return { view, material: b.material ?? 'solid', theme };
}
