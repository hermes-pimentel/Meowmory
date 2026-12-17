import type { ThemePref } from './types';

/** O material da janela (Mica/acrílico) é claro ou escuro conforme o núcleo; avisa a cada troca. */
function syncWindow(dark: boolean): void {
  if (!('__TAURI_INTERNALS__' in window)) return;
  void import('@tauri-apps/api/core').then(({ invoke }) => invoke('sync_theme', { dark }).catch(() => {}));
}

let media: MediaQueryList | null = null;
let follow: (() => void) | null = null;

/** Grava `data-theme` em <html>. Em "sistema", acompanha a troca de tema do Windows ao vivo. */
export function applyTheme(pref: ThemePref): void {
  const root = document.documentElement;
  media ??= window.matchMedia('(prefers-color-scheme: dark)');
  if (follow) media.removeEventListener('change', follow);
  follow = null;
  if (pref === 'system') {
    const mq = media;
    follow = () => {
      root.dataset.theme = mq.matches ? 'dark' : 'light';
      syncWindow(mq.matches);
    };
    mq.addEventListener('change', follow);
    follow();
  } else {
    root.dataset.theme = pref;
    syncWindow(pref === 'dark');
  }
}
