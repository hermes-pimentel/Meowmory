import type { Api, HistoryQuery } from './api';
import type { ClipView, Counts, Kind, Settings, SettingsView } from './types';

interface Rec {
  view: ClipView;
  text: string | null;
}

let seq = 0;
const minutesAgo = (m: number) => new Date(Date.now() - m * 60_000).toISOString();
const shot = (fill: string) =>
  `data:image/svg+xml;utf8,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 90"><rect width="160" height="90" fill="${fill}"/>` +
      `<rect x="10" y="10" width="64" height="8" rx="2" fill="#9aa4b1"/>` +
      `<rect x="10" y="26" width="140" height="54" rx="3" fill="#ffffff" opacity=".8"/></svg>`,
  )}`;

function rec(kind: Kind, mins: number, text: string, extra: Partial<ClipView> = {}): Rec {
  return {
    text: kind === 'image' ? null : text,
    view: {
      id: `mock-${++seq}`,
      kind,
      capturedAt: minutesAgo(mins),
      preview: text.slice(0, 300),
      lang: null,
      chars: [...text].length,
      lines: text.split('\n').length,
      image: null,
      thumb: null,
      file: null,
      recent: false,
      ...extra,
    },
  };
}

const DAY = 60 * 24;
const seed: Rec[] = [
  rec('text', 0.2, 'Reunião com a Ana remarcada para quinta, 15h. Levar o contrato assinado.'),
  rec('link', 4, 'https://github.com/tauri-apps/tauri/discussions/11234'),
  rec('code', 12, 'cargo tauri build --bundles nsis', { lang: 'shell' }),
  rec('image', 20, '', { image: { width: 2560, height: 1440, bytes: 1_873_402 }, thumb: shot('#d9dee5') }),
  rec('code', 47, 'fn total(itens: &[Item]) -> f64 {\n    itens.iter().map(|i| i.preco * i.qtd as f64).sum()\n}', { lang: 'rust' }),
  rec('text', 95, 'Rua Harmonia, 1250 — Vila Madalena, São Paulo - SP, 05435-001'),
  rec('link', 160, 'https://www.figma.com/design/k3Yt/Meowmory?node-id=12-40'),
  rec('code', 60 * 20, '{\n  "nome": "Meowmory",\n  "versao": "0.1.0"\n}', { lang: 'json' }),
  rec('text', 60 * 22, 'Segue o orçamento revisado.\nO frete entra na próxima nota.\nQualquer dúvida, me chama.'),
  rec('code', 60 * 26, "SELECT cliente, SUM(valor) FROM pedidos\nWHERE data >= '2026-12-01'\nGROUP BY cliente;", { lang: 'sql' }),
  rec('text', DAY * 2, 'Protocolo 2026-118734 — atendimento da operadora.'),
  rec('link', DAY * 3, 'https://docs.rs/clipboard-win/latest/clipboard_win/'),
  rec('image', DAY * 3 + 30, '', { image: { width: 1920, height: 1080, bytes: 948_211 }, thumb: shot('#e6e1d8') }),
  rec('text', DAY * 9, 'Aniversário da Bia: 22/12. Comprar o livro da lista.'),
  rec('code', DAY * 40, 'git log --oneline -20', { lang: 'shell' }),
];
// `?vazio` na URL mostra os estados vazios.
const data: Rec[] = new URLSearchParams(location.search).has('vazio') ? [] : seed;

export function mockApi(): Api {
  let settings: Settings = {
    hotkey: 'win-alt-v',
    limits: { maxItems: 5000, maxDays: 90, maxMb: 1024 },
    captureImages: true,
    paused: false,
    theme: 'system',
    autostart: true,
    language: (new URLSearchParams(location.search).get('lang') === 'pt' ? 'pt' : 'en'),
  };
  const changedCbs = new Set<() => void>();
  const shownCbs = new Set<() => void>();
  const settingsCbs = new Set<(s: SettingsView) => void>();
  const view = (): SettingsView => ({
    settings,
    archiveDir: 'C:\\Users\\you\\Documents\\Meowmory',
    hotkeyOk: true,
    version: '0.1.0',
  });
  const relabel = () =>
    data.forEach((r, i) => {
      r.view.recent = i < 10;
      r.view.file = i < 10 ? null : `C:\\Users\\you\\Documents\\Meowmory\\${r.view.id}.md`;
    });
  const changed = () => {
    relabel();
    changedCbs.forEach((cb) => cb());
  };
  const find = (id: string) => data.findIndex((r) => r.view.id === id);
  const sub = <T>(set: Set<T>, cb: T) => {
    set.add(cb);
    return Promise.resolve(() => {
      set.delete(cb);
    });
  };
  relabel();

  return {
    listRecent: async () => data.slice(0, 10).map((r) => r.view),
    listHistory: async ({ kind, query, offset, limit }: HistoryQuery) => {
      const q = query.trim().toLowerCase();
      const key = (r: Rec) => (r.text ?? `imagem ${r.view.image?.width}x${r.view.image?.height}`).toLowerCase();
      const hits = data.filter((r) => !q || key(r).includes(q));
      const counts: Counts = { all: hits.length, text: 0, link: 0, code: 0, image: 0 };
      hits.forEach((r) => counts[r.view.kind]++);
      const filtered = hits.filter((r) => !kind || r.view.kind === kind);
      return { items: filtered.slice(offset, offset + limit).map((r) => r.view), total: filtered.length, counts, loading: false };
    },
    clipContent: async (id) => {
      const r = data[find(id)];
      if (!r) throw 'recorte não encontrado';
      return r.view.kind === 'image' ? { text: null, imagePath: r.view.thumb } : { text: r.text, imagePath: null };
    },
    copyClip: async (id) => {
      const i = find(id);
      if (i < 0) throw 'recorte não encontrado';
      const now = new Date().toISOString();
      if (i < 10) {
        const [r] = data.splice(i, 1);
        r.view.capturedAt = now;
        data.unshift(r);
      } else {
        const r = data[i];
        data.unshift({ text: r.text, view: { ...r.view, id: `mock-${++seq}`, capturedAt: now } });
      }
      changed();
    },
    deleteClip: async (id) => {
      const i = find(id);
      if (i < 0) throw 'recorte não encontrado';
      data.splice(i, 1);
      changed();
    },
    getSettings: async () => view(),
    setSettings: async (next) => {
      settings = structuredClone(next);
      settingsCbs.forEach((cb) => cb(view()));
      changed();
      return view();
    },
    previewPrune: async (limits) => {
      const archived = data.slice(10).reverse(); // mais antigo primeiro
      const cutoff = limits.maxDays === null ? null : Date.now() - limits.maxDays * DAY * 60_000;
      const byDays = cutoff === null ? 0 : archived.filter((r) => new Date(r.view.capturedAt).getTime() < cutoff).length;
      const byItems = limits.maxItems === null ? 0 : Math.max(0, archived.length - limits.maxItems);
      const count = Math.max(byDays, byItems);
      return { count, bytes: count * 2048 };
    },
    openArchiveDir: async () => console.info('[mock] abrir pasta'),
    revealClip: async (id) => console.info('[mock] mostrar na pasta', id),
    openLink: async (url) => console.info('[mock] abrir link', url),
    hidePanel: async () => console.info('[mock] esconder painel'),
    openMain: async () => console.info('[mock] abrir janela completa'),
    setPaused: async (paused) => {
      settings = { ...settings, paused };
      settingsCbs.forEach((cb) => cb(view()));
    },
    onChanged: (cb) => sub(changedCbs, cb),
    onPanelShown: (cb) => sub(shownCbs, cb),
    onSettings: (cb) => sub(settingsCbs, cb),
    fileUrl: (path) => path,
  };
}
