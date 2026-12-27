export type RecordDates = { createdAt?: string | null; modifiedAt?: string | null };

export const dateSortOptions = [
  { value: 'first-created', label: 'First Created' },
  { value: 'last-created', label: 'Last Created' },
  { value: 'first-modified', label: 'First Modified' },
  { value: 'last-modified', label: 'Last Modified' }
] as const;

export type DateSort = (typeof dateSortOptions)[number]['value'];
export type ListingSort = DateSort | 'default';

export function compareByDate(
  a: RecordDates & { id?: number },
  b: RecordDates & { id?: number },
  sort: ListingSort
): number {
  if (sort === 'default') return 0;
  const modified = sort === 'first-modified' || sort === 'last-modified';
  const descending = sort === 'last-created' || sort === 'last-modified';
  const aDate = (modified && a.modifiedAt) || a.createdAt || '';
  const bDate = (modified && b.modifiedAt) || b.createdAt || '';
  if (Boolean(aDate) !== Boolean(bDate)) return aDate ? -1 : 1;
  const order = aDate.localeCompare(bDate) || (a.id ?? 0) - (b.id ?? 0);
  return descending ? -order : order;
}
