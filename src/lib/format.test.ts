import { beforeEach, describe, expect, it } from 'vitest';
import { setLang } from './copy';
import {
  dayLabel,
  firstLine,
  formatBytes,
  formatCount,
  fullDate,
  groupByDay,
  linkParts,
  metaLine,
  relativeTime,
} from './format';
import type { ClipView } from './types';

// Horas locais: os testes não dependem do fuso da máquina. 16/12/2026 é uma quarta-feira.
const at = (y: number, m: number, d: number, h = 0, min = 0, s = 0) => new Date(y, m, d, h, min, s).toISOString();
const now = new Date(2026, 11, 16, 15, 0, 0);

const clip = (over: Partial<ClipView>): ClipView => ({
  id: 'x',
  kind: 'text',
  capturedAt: at(2026, 11, 16, 14, 58),
  preview: 'oi',
  lang: null,
  chars: 2,
  lines: 1,
  image: null,
  thumb: null,
  file: null,
  recent: true,
  ...over,
});

beforeEach(() => setLang('pt'));

describe('relativeTime', () => {
  it('fala como gente', () => {
    expect(relativeTime(at(2026, 11, 16, 14, 59, 30), now)).toBe('agora');
    expect(relativeTime(at(2026, 11, 16, 14, 57), now)).toBe('há 3 min');
    expect(relativeTime(at(2026, 11, 16, 14, 0, 1), now)).toBe('há 59 min');
    expect(relativeTime(at(2026, 11, 16, 9, 5), now)).toBe('09:05');
    expect(relativeTime(at(2026, 11, 15, 22, 10), now)).toBe('ontem, 22:10');
    expect(relativeTime(at(2026, 11, 2, 10), now)).toBe('2 dez');
    expect(relativeTime(at(2025, 11, 2, 10), now)).toBe('2 dez 2025');
  });
});

describe('dayLabel e fullDate', () => {
  it('agrupa por dia com nomes curtos', () => {
    expect(dayLabel(at(2026, 11, 16, 8), now)).toBe('Hoje');
    expect(dayLabel(at(2026, 11, 15, 8), now)).toBe('Ontem');
    expect(dayLabel(at(2026, 11, 14, 8), now)).toBe('Segunda-feira');
    expect(dayLabel(at(2026, 11, 2, 8), now)).toBe('2 de dezembro');
    expect(dayLabel(at(2025, 11, 2, 8), now)).toBe('2 de dezembro de 2025');
  });
  it('data por extenso', () => {
    expect(fullDate(at(2026, 11, 16, 14, 32))).toBe('quarta-feira, 16 de dezembro de 2026 às 14:32');
  });
});

describe('números', () => {
  it('bytes e contagens em pt-BR', () => {
    expect(formatBytes(0)).toBe('0 B');
    expect(formatBytes(532)).toBe('532 B');
    expect(formatBytes(2048)).toBe('2 KB');
    expect(formatBytes(1_258_291)).toBe('1,2 MB');
    expect(formatBytes(15 * 1024 * 1024)).toBe('15 MB');
    expect(formatBytes(1.5 * 1024 ** 3)).toBe('1,5 GB');
    expect(formatCount(1234)).toBe('1.234');
  });
});

describe('textos das linhas', () => {
  it('primeira linha e partes do link', () => {
    expect(firstLine('\n\n  olá mundo  \nsegunda')).toBe('olá mundo');
    expect(linkParts('https://www.github.com/tauri-apps/tauri?x=1')).toEqual({ host: 'github.com', rest: '/tauri-apps/tauri?x=1' });
    expect(linkParts('http://exemplo.com/')).toEqual({ host: 'exemplo.com', rest: '' });
  });
  it('linha de metadados por tipo', () => {
    expect(metaLine(clip({ kind: 'code', lang: 'rust' }), now)).toBe('Código · Rust · há 2 min');
    expect(metaLine(clip({ kind: 'text', lines: 3 }), now)).toBe('Texto · 3 linhas · há 2 min');
    const img = clip({ kind: 'image', image: { width: 2560, height: 1440, bytes: 1_258_291 }, capturedAt: at(2026, 11, 16, 9, 5) });
    expect(metaLine(img, now)).toBe('Imagem · 1,2 MB · 09:05');
  });
  it('agrupa por dia mantendo o índice global', () => {
    const items = [clip({ id: 'a' }), clip({ id: 'b' }), clip({ id: 'c', capturedAt: at(2026, 11, 15, 10) })];
    const groups = groupByDay(items, now);
    expect(groups.map((g) => [g.label, g.items.map((i) => i.index)])).toEqual([
      ['Hoje', [0, 1]],
      ['Ontem', [2]],
    ]);
  });
});

describe('English (default)', () => {
  it('speaks English', () => {
    setLang('en');
    expect(relativeTime(at(2026, 11, 16, 14, 57), now)).toBe('3 min ago');
    expect(relativeTime(at(2026, 11, 15, 22, 10), now)).toBe('yesterday, 22:10');
    expect(relativeTime(at(2026, 11, 2, 10), now)).toBe('Dec 2');
    expect(dayLabel(at(2026, 11, 14, 8), now)).toBe('Monday');
    expect(dayLabel(at(2025, 11, 2, 8), now)).toBe('December 2, 2025');
    expect(fullDate(at(2026, 11, 16, 14, 32))).toBe('Wednesday, December 16, 2026 at 14:32');
    expect(formatBytes(1_258_291)).toBe('1.2 MB');
    expect(formatCount(1234)).toBe('1,234');
    expect(metaLine(clip({ kind: 'code', lang: 'rust' }), now)).toBe('Code · Rust · 2 min ago');
  });
});
