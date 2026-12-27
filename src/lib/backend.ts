import type { RecordDates } from './date-sort';
import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { writable } from 'svelte/store';

const taskLabels: Record<string, string> = {
  list_fragrances: 'Loading fragrances…',
  get_fragrance_accords: 'Calculating main accords…',
  list_fragrance_accords: 'Loading fragrance accords…',
  list_note_images: 'Loading perfume notes…',
  get_note_usage: 'Loading note relationships…',
  save_fragrance: 'Saving fragrance…',
  update_fragrance: 'Saving changes…',
  delete_fragrance: 'Deleting fragrance…',
  create_note: 'Adding note…',
  search_parfumo_notes: 'Searching Parfumo…',
  save_parfumo_note: 'Saving Parfumo note…',
  rename_note: 'Renaming note…',
  delete_note: 'Deleting note…',
  set_note_image: 'Saving note image…',
  remove_note_image: 'Removing note image…',
  set_note_categories: 'Saving note categories…',
  get_backup_folder: 'Loading backup settings…',
  set_backup_folder: 'Setting up local backups…',
  get_webdav_backup: 'Loading WebDAV settings…',
  set_webdav_backup: 'Connecting WebDAV backup…',
  disconnect_webdav_backup: 'Disconnecting WebDAV backup…',
  sync_from_webdav: 'Syncing from WebDAV…',
  backup_status: 'Checking backup status…',
  retry_backup: 'Retrying backup…',
  export_fragrances_csv: 'Exporting fragrances…',
  import_fragrances_csv: 'Importing fragrances…',
  export_notes_csv: 'Exporting notes…',
  import_notes_csv: 'Importing notes…',
  parfumo_status: 'Checking Parfumo connection…',
  open_parfumo_login: 'Opening Parfumo…',
  save_parfumo_session: 'Saving Parfumo session…',
  disconnect_parfumo: 'Disconnecting Parfumo…',
  reset_parfumo_browser: 'Clearing Parfumo browser data…'
};

const pendingTasks = new Map<number, string>();
let nextTaskId = 0;
export const activeBackendTasks = writable<string[]>([]);

async function invoke<T>(command: string, args?: Parameters<typeof tauriInvoke>[1]): Promise<T> {
  const taskId = ++nextTaskId;
  pendingTasks.set(taskId, taskLabels[command] ?? 'Working…');
  activeBackendTasks.set([...pendingTasks.values()]);
  try {
    return await tauriInvoke<T>(command, args);
  } finally {
    pendingTasks.delete(taskId);
    activeBackendTasks.set([...pendingTasks.values()]);
  }
}

export type Fragrance = RecordDates & {
  id?: number; collection: string; name: string; brand: string; year: number;
  audience: string; concentration: string; description: string; topNotes: string[]; heartNotes: string[];
  baseNotes: string[]; perfumer: string; bottleRating: number | null;
  ratings: { scent: number | null; longevity: number | null; sillage: number | null; bottle: number | null; valueForMoney: number | null };
  ratingCount: number | null; priority: number; imageUrl: string;
  shelf: 'Collection' | 'Wishlist' | 'Empties'; bottlesOwned: number; bottlesFinished: number; favourite: boolean; priceBought: number | null; currentPrice: number | null;
};

export type CustomList = RecordDates & { name: string; members: [string, string][] };
export type ListEdit = { action: 'create' | 'delete' } | { action: 'rename'; name: string } | { action: 'member'; id: number; included: boolean };
export type NoteImage = RecordDates & { name: string; imageUrl: string; parfumoUrl: string; categories: string[]; usageCount: number };
export type NoteUsage = {
  fragrances: { id: number; positions: ('Top' | 'Heart' | 'Base')[] }[];
  pairings: { name: string; fragranceIds: number[] }[];
};
export type NoteMetadataCandidate = [name: string, savedCategories: string];
export type NoteMetadataProgress = { checked: number; total: number | null; updated: number; failed: number };
type NoteMetadataBatch = { checked: number; updated: number; failed: string[]; lastFailure: string | null; error: string | null };
export type CategorySuggestion = { label: string; draft: string; caret: number };
export type AccordBar = { key: string; label: string; score: number; relativeStrength: number; contributingNotes: string[] };
export type AccordMatch = Pick<AccordBar, 'key' | 'label' | 'contributingNotes'>;
export type FragranceAccordIndex = Record<number, AccordMatch[]>;
export type ParfumoNote = { name: string; imageUrl: string; parfumoUrl: string; categories?: string[] };
export type ParfumoFragranceResult = { name: string; url: string; imageUrl: string };
export type ParfumoFragranceDraft = Pick<Fragrance, 'name' | 'brand' | 'audience' | 'concentration' | 'perfumer' | 'description' | 'imageUrl' | 'topNotes' | 'heartNotes' | 'baseNotes'> & { year: number | null; notes: ParfumoNote[]; sourceUrl: string; warnings: string[] };
export type CsvImportReport = { imported: number; duplicates: string[] };
export type ParfumoStatus = { connected: boolean; cookieCount: number };
export type WebdavBackup = { url: string; username: string; needsSync: boolean };
export type WebdavSyncReport = { fragrancesAdded: number; fragrancesUpdated: number; notesAdded: number; notesUpdated: number; referencesAdded: number };
export type BackupStatus = { state: 'idle' | 'queued' | 'running' | 'error'; error: string | null };

export const backend = {
  customLists: () => invoke<CustomList[]>('custom_lists'),
  editList: (list: string, edit: ListEdit) => invoke<CustomList[]>('edit_list', {list, edit}),
  listFragrances: () => invoke<Fragrance[]>('list_fragrances'),
  copyFragranceImage: (id: number) => tauriInvoke<void>('copy_fragrance_image', { id }),
  getFragranceAccords: (fragranceId: number) => invoke<AccordBar[]>('get_fragrance_accords', { fragranceId }),
  listFragranceAccords: () => invoke<FragranceAccordIndex>('list_fragrance_accords'),
  saveFragrance: (fragrance: Fragrance, parfumoNotes: ParfumoNote[] = []) => invoke<RecordDates & { id: number }>('save_fragrance', { fragrance, parfumoNotes }),
  updateFragrance: (fragrance: Fragrance, parfumoNotes: ParfumoNote[] = []) => invoke<RecordDates>('update_fragrance', { fragrance, parfumoNotes }),
  changeFragrancePriority: (id: number, priority?: number) =>
    tauriInvoke<RecordDates & { priority: number; backupError: string | null }>('change_fragrance_priority', { id, priority }),
  deleteFragrance: (id: number) => invoke<void>('delete_fragrance', { id }),
  listNoteImages: () => invoke<NoteImage[]>('list_note_images'),
  getNoteUsage: (name: string) => invoke<NoteUsage>('get_note_usage', { name }),
  createNote: (name: string) => invoke<NoteImage>('create_note', { name }),
  searchParfumoFragrances: (query: string) => invoke<ParfumoFragranceResult[]>('search_parfumo_fragrances', { query }),
  importParfumoFragrance: (url: string) => invoke<ParfumoFragranceDraft>('import_parfumo_fragrance', { url }),
  searchParfumoNotes: (query: string) => invoke<ParfumoNote[]>('search_parfumo_notes', { query }),
  saveParfumoNote: (note: ParfumoNote) => invoke<NoteImage>('save_parfumo_note', { note }),
  noteMetadataCandidates: (replaceExisting: boolean) =>
    tauriInvoke<NoteMetadataCandidate[]>('note_metadata_candidates', { replaceExisting }),
  refreshNoteMetadataBatch: (notes: NoteMetadataCandidate[], interactive: boolean) =>
    tauriInvoke<NoteMetadataBatch>('refresh_note_metadata_batch', { notes, interactive }),
  renameNote: (oldName: string, newName: string) => invoke<NoteImage>('rename_note', { oldName, newName }),
  deleteNote: (name: string) => invoke<void>('delete_note', { name }),
  setNoteImage: (name: string, imageUrl: string) => invoke<NoteImage>('set_note_image', { name, imageUrl }),
  removeNoteImage: (name: string) => invoke<NoteImage>('remove_note_image', { name }),
  setNoteCategories: (name: string, draft: string) => invoke<NoteImage>('set_note_categories', { name, draft }),
  suggestNoteCategories: (name: string, draft: string, caret: number) =>
    tauriInvoke<CategorySuggestion[]>('suggest_note_categories', { name, draft, caret }),
  getBackupFolder: () => invoke<string | null>('get_backup_folder'),
  setBackupFolder: (folder: string) => invoke<void>('set_backup_folder', { folder }),
  getWebdavBackup: () => invoke<WebdavBackup | null>('get_webdav_backup'),
  setWebdavBackup: (url: string, username: string, password: string) => invoke<WebdavBackup>('set_webdav_backup', { url, username, password }),
  disconnectWebdavBackup: () => invoke<void>('disconnect_webdav_backup'),
  syncFromWebdav: () => invoke<WebdavSyncReport | null>('sync_from_webdav'),
  getBackupStatus: () => invoke<BackupStatus>('backup_status'),
  retryBackup: () => invoke<void>('retry_backup'),
  exportFragrancesCsv: (path: string) => invoke<void>('export_fragrances_csv', { path }),
  importFragrancesCsv: (content: string) => invoke<CsvImportReport>('import_fragrances_csv', { content }),
  exportNotesCsv: (path: string) => invoke<void>('export_notes_csv', { path }),
  importNotesCsv: (content: string) => invoke<CsvImportReport>('import_notes_csv', { content }),
  parfumoStatus: () => invoke<ParfumoStatus>('parfumo_status'),
  openParfumoLogin: () => invoke<void>('open_parfumo_login'),
  saveParfumoSession: () => invoke<ParfumoStatus>('save_parfumo_session'),
  disconnectParfumo: () => invoke<void>('disconnect_parfumo'),
  resetParfumoBrowser: () => invoke<void>('reset_parfumo_browser')
};
