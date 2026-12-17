import { mount } from 'svelte';
import './styles/tokens.css';
import './styles/base.css';
import { api } from './lib/api';
import { boot } from './lib/boot';
import { setLang } from './lib/copy';
import { applyTheme } from './lib/theme';
import App from './main/App.svelte';
import Panel from './panel/Panel.svelte';

const b = boot();
const root = document.documentElement;
root.dataset.view = b.view;
root.dataset.material = b.material;
applyTheme(b.theme);

// Language comes from settings (the boot script of a long-lived window can be stale).
const initial = await api.getSettings();
setLang(initial.settings.language);
root.lang = initial.settings.language === 'pt' ? 'pt-BR' : 'en';

// Theme changes apply live; a language change reloads the window.
void api.onSettings((s) => {
  applyTheme(s.settings.theme);
  if (s.settings.language !== initial.settings.language) location.reload();
});

mount(b.view === 'panel' ? Panel : App, { target: document.getElementById('app')! });
