// Every visible string, in English (default) and Portuguese. Never write UI text outside this file.
// `t` is a live binding: `setLang` runs at boot, before any component renders; changing the
// language in Settings reloads each window.

export type Lang = 'en' | 'pt';

const codeLangs: Record<string, string> = {
  rust: 'Rust', python: 'Python', javascript: 'JavaScript', typescript: 'TypeScript', csharp: 'C#',
  java: 'Java', go: 'Go', sql: 'SQL', html: 'HTML', css: 'CSS', json: 'JSON', shell: 'Shell',
  powershell: 'PowerShell',
};

const hotkeys = {
  'win-alt-v': 'Win + Alt + V',
  'ctrl-alt-v': 'Ctrl + Alt + V',
  'ctrl-shift-v': 'Ctrl + Shift + V',
  'alt-shift-v': 'Alt + Shift + V',
};

const en = {
  appName: 'Meowmory',
  kinds: { text: 'Text', link: 'Link', code: 'Code', image: 'Image' },
  nav: { all: 'All', text: 'Text', link: 'Links', code: 'Code', image: 'Images', settings: 'Settings' },
  lang: codeLangs,
  panel: {
    empty: 'Nothing copied yet.',
    emptyHint: 'Whatever you copy shows up here.',
    paused: 'Paused',
    pause: 'Pause capture',
    resume: 'Resume capture',
    openFull: 'Open full history',
    hintNav: 'move',
    hintCopy: 'copy',
    hintDelete: 'delete',
  },
  row: {
    copied: 'Copied',
    lines: (n: number) => `${n} lines`,
    image: (w: number, h: number) => `Image ${w} × ${h}`,
  },
  history: {
    search: 'Search history',
    count: (n: number, formatted: string) => (n === 1 ? '1 clip' : `${formatted} clips`),
    loading: 'Reading the clips folder…',
    emptyAll: 'Nothing copied yet. Everything you copy shows up here, and the 10 most recent are one Win + Alt + V away.',
    emptyKind: 'No clips in this category.',
    emptySearch: (q: string) => `Nothing found for “${q}”.`,
  },
  detail: {
    none: 'Pick a clip to see all of it.',
    copy: 'Copy',
    copied: 'Copied',
    reveal: 'Show in folder',
    openLink: 'Open in browser',
    delete: 'Delete',
    confirmDelete: 'Delete it?',
    inRecent: 'Among the 10 recent',
    imageInfo: (w: number, h: number, size: string) => `${w} × ${h} · PNG · ${size}`,
  },
  status: { capturing: 'Capturing', paused: 'Paused', pause: 'Pause', resume: 'Resume' },
  settings: {
    title: 'Settings',
    shortcutGroup: 'Shortcut',
    shortcutLabel: 'Open recent clips',
    shortcutHelp: 'Works in any app.',
    shortcutTaken: 'Another app already uses this shortcut. Pick a different one.',
    archiveGroup: 'Archive',
    folderLabel: 'Folder',
    openFolder: 'Open folder',
    maxItems: 'Keep at most',
    maxItemsUnit: 'clips',
    maxDays: 'Delete clips older than',
    maxDaysUnit: 'days',
    maxMb: 'Cap the folder at',
    maxMbUnit: 'MB',
    pruneWarn: (n: string, size: string) => `With these limits, ${n} old clips (${size}) will be deleted now.`,
    apply: 'Apply',
    cancel: 'Cancel',
    captureGroup: 'Capture',
    captureImages: 'Keep images',
    pauseCapture: 'Pause capture',
    privacyNote: 'Passwords copied from managers like 1Password, Bitwarden and KeePass are left out.',
    systemGroup: 'System',
    autostart: 'Start with Windows',
    theme: 'Theme',
    themeSystem: 'System',
    themeLight: 'Light',
    themeDark: 'Dark',
    language: 'Language',
    version: (v: string) => `Meowmory ${v}`,
  },
  hotkeys,
  time: {
    now: 'now',
    minutesAgo: (n: number) => `${n} min ago`,
    yesterdayAt: (hm: string) => `yesterday, ${hm}`,
    today: 'Today',
    yesterday: 'Yesterday',
    months: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
    monthsLong: ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'],
    weekdays: ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'],
    shortDate: (d: number, mon: string) => `${mon} ${d}`,
    longDate: (d: number, month: string) => `${month} ${d}`,
    withYear: (date: string, y: number) => `${date}, ${y}`,
    full: (weekday: string, d: number, month: string, y: number, hm: string) => `${weekday}, ${month} ${d}, ${y} at ${hm}`,
    locale: 'en-US',
    decimal: '.',
  },
};

export type Strings = typeof en;

const pt: Strings = {
  appName: 'Meowmory',
  kinds: { text: 'Texto', link: 'Link', code: 'Código', image: 'Imagem' },
  nav: { all: 'Tudo', text: 'Texto', link: 'Links', code: 'Código', image: 'Imagens', settings: 'Ajustes' },
  lang: codeLangs,
  panel: {
    empty: 'Nada copiado ainda.',
    emptyHint: 'O que você copiar aparece aqui.',
    paused: 'Pausado',
    pause: 'Pausar captura',
    resume: 'Retomar captura',
    openFull: 'Abrir o histórico completo',
    hintNav: 'navegar',
    hintCopy: 'copiar',
    hintDelete: 'apagar',
  },
  row: {
    copied: 'Copiado',
    lines: (n: number) => `${n} linhas`,
    image: (w: number, h: number) => `Imagem ${w} × ${h}`,
  },
  history: {
    search: 'Buscar no histórico',
    count: (n: number, formatted: string) => (n === 1 ? '1 recorte' : `${formatted} recortes`),
    loading: 'Lendo a pasta de recortes…',
    emptyAll: 'Nada copiado ainda. Tudo o que você copiar aparece aqui, e os 10 mais recentes também ficam no Win + Alt + V.',
    emptyKind: 'Nenhum recorte nesta categoria.',
    emptySearch: (q: string) => `Nada encontrado para “${q}”.`,
  },
  detail: {
    none: 'Escolha um recorte para ver o conteúdo inteiro.',
    copy: 'Copiar',
    copied: 'Copiado',
    reveal: 'Mostrar na pasta',
    openLink: 'Abrir no navegador',
    delete: 'Apagar',
    confirmDelete: 'Apagar mesmo?',
    inRecent: 'Entre os 10 recentes',
    imageInfo: (w: number, h: number, size: string) => `${w} × ${h} · PNG · ${size}`,
  },
  status: { capturing: 'Capturando', paused: 'Pausado', pause: 'Pausar', resume: 'Retomar' },
  settings: {
    title: 'Ajustes',
    shortcutGroup: 'Atalho',
    shortcutLabel: 'Abrir os recentes',
    shortcutHelp: 'Funciona em qualquer programa.',
    shortcutTaken: 'Outro programa já usa esse atalho. Escolha outro.',
    archiveGroup: 'Arquivo',
    folderLabel: 'Pasta',
    openFolder: 'Abrir pasta',
    maxItems: 'Guardar no máximo',
    maxItemsUnit: 'recortes',
    maxDays: 'Apagar recortes com mais de',
    maxDaysUnit: 'dias',
    maxMb: 'Limitar a pasta a',
    maxMbUnit: 'MB',
    pruneWarn: (n: string, size: string) => `Com esses limites, ${n} recortes antigos (${size}) serão apagados agora.`,
    apply: 'Aplicar',
    cancel: 'Cancelar',
    captureGroup: 'Captura',
    captureImages: 'Guardar imagens',
    pauseCapture: 'Pausar captura',
    privacyNote: 'Senhas copiadas de gerenciadores como 1Password, Bitwarden e KeePass ficam de fora.',
    systemGroup: 'Sistema',
    autostart: 'Iniciar com o Windows',
    theme: 'Tema',
    themeSystem: 'Sistema',
    themeLight: 'Claro',
    themeDark: 'Escuro',
    language: 'Idioma',
    version: (v: string) => `Meowmory ${v}`,
  },
  hotkeys,
  time: {
    now: 'agora',
    minutesAgo: (n: number) => `há ${n} min`,
    yesterdayAt: (hm: string) => `ontem, ${hm}`,
    today: 'Hoje',
    yesterday: 'Ontem',
    months: ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'],
    monthsLong: ['janeiro', 'fevereiro', 'março', 'abril', 'maio', 'junho', 'julho', 'agosto', 'setembro', 'outubro', 'novembro', 'dezembro'],
    weekdays: ['Domingo', 'Segunda-feira', 'Terça-feira', 'Quarta-feira', 'Quinta-feira', 'Sexta-feira', 'Sábado'],
    shortDate: (d: number, mon: string) => `${d} ${mon}`,
    longDate: (d: number, month: string) => `${d} de ${month}`,
    withYear: (date: string, y: number) => (date.includes(' de ') ? `${date} de ${y}` : `${date} ${y}`),
    full: (weekday: string, d: number, month: string, y: number, hm: string) =>
      `${weekday.toLowerCase()}, ${d} de ${month} de ${y} às ${hm}`,
    locale: 'pt-BR',
    decimal: ',',
  },
};

const dicts: Record<Lang, Strings> = { en, pt };

export let t: Strings = en;
export let lang: Lang = 'en';

export function setLang(l: Lang): void {
  lang = l === 'pt' ? 'pt' : 'en';
  t = dicts[lang];
}
