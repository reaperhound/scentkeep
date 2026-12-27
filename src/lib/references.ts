import type { RecordDates } from './date-sort';
import { invoke, isTauri } from '@tauri-apps/api/core';

export type ReferenceDraft = {
  title: string;
  url: string;
  note: string;
  thumbnail: string;
  tags: string[];
};

export type Reference = ReferenceDraft & RecordDates & { id: number };

const storageKey = 'scentkeep.references';

export function webUrl(value: string): URL | null {
  try {
    const url = new URL(value.trim());
    return url.protocol === 'https:' || url.protocol === 'http:' ? url : null;
  } catch {
    return null;
  }
}

export function parseTags(value: string): string[] {
  const tags = new Map<string, string>();
  for (const part of value.split(',')) {
    const tag = part.trim();
    if (tag && !tags.has(tag.toLowerCase())) tags.set(tag.toLowerCase(), tag);
  }
  return [...tags.values()];
}

function browserReferences(): Reference[] {
  const entries: Reference[] = JSON.parse(localStorage.getItem(storageKey) ?? '[]');
  return entries.map((entry) => ({ ...entry, createdAt: entry.createdAt ?? browserTimestamp(entry.id) }));
}

function browserTimestamp(time: number) {
  return new Date(time).toISOString().slice(0, -1).replace('T', ' ');
}

export const references = {
  async list(): Promise<Reference[]> {
    return isTauri() ? invoke('list_references') : browserReferences();
  },
  async save(id: number | null, draft: ReferenceDraft): Promise<Reference> {
    if (isTauri()) return invoke('save_reference', { id, draft });

    const entries = browserReferences();
    const previous = entries.find((entry) => entry.id === id);
    if (id !== null && !previous) {
      throw new Error('This reference was deleted.');
    }
    const now = Date.now();
    const entry = {
      ...draft,
      id: id ?? Math.max(now, (entries[0]?.id ?? 0) + 1),
      createdAt: previous?.createdAt ?? browserTimestamp(now),
      modifiedAt: previous ? browserTimestamp(now) : null
    };
    const updated = id === null ? [entry, ...entries] : entries.map((item) => item.id === id ? entry : item);
    localStorage.setItem(storageKey, JSON.stringify(updated));
    return entry;
  },
  async delete(id: number): Promise<void> {
    if (isTauri()) return invoke('delete_reference', { id });
    localStorage.setItem(storageKey, JSON.stringify(browserReferences().filter((entry) => entry.id !== id)));
  }
};

export async function makeThumbnail(file: File): Promise<string> {
  if (!file.type.startsWith('image/')) throw new Error('Choose an image file.');
  const source = URL.createObjectURL(file);
  try {
    const image = new Image();
    image.src = source;
    await image.decode();
    const scale = Math.min(1, 512 / Math.max(image.naturalWidth, image.naturalHeight));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(image.naturalWidth * scale));
    canvas.height = Math.max(1, Math.round(image.naturalHeight * scale));
    const context = canvas.getContext('2d', { alpha: false });
    if (!context) throw new Error('Image processing unavailable.');
    context.fillStyle = '#fff';
    context.fillRect(0, 0, canvas.width, canvas.height);
    context.drawImage(image, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL('image/jpeg', 0.86);
  } finally {
    URL.revokeObjectURL(source);
  }
}
