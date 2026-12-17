import { t } from './copy';
import type { ClipView, Kind } from './types';

const pad = (n: number) => String(n).padStart(2, '0');
const hhmm = (d: Date) => `${pad(d.getHours())}:${pad(d.getMinutes())}`;
const dayStart = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
const daysBetween = (a: Date, b: Date) => Math.round((dayStart(b) - dayStart(a)) / 86_400_000);

export function relativeTime(iso: string, now: Date): string {
  const d = new Date(iso);
  const tm = t.time;
  const secs = (now.getTime() - d.getTime()) / 1000;
  if (secs < 45) return tm.now;
  if (secs < 3600) return tm.minutesAgo(Math.max(1, Math.floor(secs / 60)));
  const days = daysBetween(d, now);
  if (days === 0) return hhmm(d);
  if (days === 1) return tm.yesterdayAt(hhmm(d));
  const base = tm.shortDate(d.getDate(), tm.months[d.getMonth()]);
  return d.getFullYear() === now.getFullYear() ? base : `${base} ${d.getFullYear()}`;
}

export function dayLabel(iso: string, now: Date): string {
  const d = new Date(iso);
  const tm = t.time;
  const days = daysBetween(d, now);
  if (days === 0) return tm.today;
  if (days === 1) return tm.yesterday;
  if (days > 1 && days < 7) return tm.weekdays[d.getDay()];
  const base = tm.longDate(d.getDate(), tm.monthsLong[d.getMonth()]);
  return d.getFullYear() === now.getFullYear() ? base : tm.withYear(base, d.getFullYear());
}

export function fullDate(iso: string): string {
  const d = new Date(iso);
  const tm = t.time;
  return tm.full(tm.weekdays[d.getDay()], d.getDate(), tm.monthsLong[d.getMonth()], d.getFullYear(), hhmm(d));
}

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  const units = ['KB', 'MB', 'GB'];
  let v = n / 1024;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  const s = v < 10 ? v.toFixed(1).replace(/\.0$/, '').replace('.', t.time.decimal) : String(Math.round(v));
  return `${s} ${units[i]}`;
}

export function formatCount(n: number): string {
  return new Intl.NumberFormat(t.time.locale).format(n);
}

export function firstLine(s: string): string {
  const line = s.split(/\r?\n/).find((l) => l.trim() !== '') ?? '';
  return line.trim().slice(0, 200);
}

export function linkParts(url: string): { host: string; rest: string } {
  const s = url.trim().replace(/^https?:\/\//i, '');
  const cut = s.search(/[/?#]/);
  const host = (cut === -1 ? s : s.slice(0, cut)).replace(/^www\./i, '');
  const rest = cut === -1 ? '' : s.slice(cut);
  return { host, rest: rest === '/' ? '' : rest };
}

export function kindLabel(kind: Kind): string {
  return t.kinds[kind];
}

export function langLabel(lang: string): string {
  return t.lang[lang] ?? lang;
}

export function metaLine(c: ClipView, now: Date): string {
  const parts: string[] = [kindLabel(c.kind)];
  if (c.kind === 'code') {
    if (c.lang) parts.push(langLabel(c.lang));
    else if (c.lines > 1) parts.push(t.row.lines(c.lines));
  } else if (c.kind === 'text' && c.lines > 1) {
    parts.push(t.row.lines(c.lines));
  } else if (c.kind === 'image' && c.image) {
    parts.push(formatBytes(c.image.bytes));
  }
  parts.push(relativeTime(c.capturedAt, now));
  return parts.join(' · ');
}

export interface DayGroup {
  label: string;
  items: { clip: ClipView; index: number }[];
}

export function groupByDay(items: ClipView[], now: Date): DayGroup[] {
  const out: DayGroup[] = [];
  items.forEach((clip, index) => {
    const label = dayLabel(clip.capturedAt, now);
    const last = out.at(-1);
    if (last && last.label === label) last.items.push({ clip, index });
    else out.push({ label, items: [{ clip, index }] });
  });
  return out;
}
