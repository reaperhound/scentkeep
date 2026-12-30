<script lang="ts">
  import ListingSortMenu from '$lib/ListingSortMenu.svelte';
  import type { ListingSort } from '$lib/date-sort';
  import { tick } from 'svelte';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import type { CsvImportReport, NoteImage, NoteMetadataProgress, ParfumoNote, ParfumoStatus } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';
  import NoteEditDialog from './NoteEditDialog.svelte';

  let {
    notes, visibleNotes, pagedNotes, notesByName, page, pageCount, pageSize,
    notesNeedingReview, notesNeedReviewOnly = $bindable(),
    search = $bindable(), sort = $bindable(), newNoteName = $bindable(), results, resultsOpen = $bindable(),
    highlightedResult = $bindable(), searching, searchError, savingResult, status,
    refreshingMetadata, metadataProgress, success, error, csvReport, csvBusy, listElement = $bindable(),
    onImport, onExport, onCreate, onResultKeydown, onSelectResult, onRefreshMetadata,
    onStartFragrance, onRename, onDelete, onSaveCategories, onSetImage, onRemoveImage, onChangePage, onOpenNote, onSaved
  }: {
    notes: string[]; visibleNotes: string[]; pagedNotes: string[]; notesByName: Map<string, NoteImage>;
    notesNeedingReview: Set<string>; notesNeedReviewOnly: boolean;
    page: number; pageCount: number; pageSize: number; search: string; sort: ListingSort; newNoteName: string;
    results: ParfumoNote[]; resultsOpen: boolean; highlightedResult: number; searching: boolean;
    searchError: string; savingResult: boolean; status: ParfumoStatus | null;
    refreshingMetadata: 'missing' | 'existing' | null; success: string; error: string;
    metadataProgress: NoteMetadataProgress | null;
    csvReport: { kind: 'fragrances' | 'notes'; result: CsvImportReport } | null; csvBusy: boolean;
    listElement: HTMLDivElement | undefined; onImport: (event: Event) => void; onExport: () => void;
    onCreate: () => void; onResultKeydown: (event: KeyboardEvent) => void; onSelectResult: (note: ParfumoNote) => void;
    onRefreshMetadata: (scope: 'missing' | 'existing') => void; onStartFragrance: () => void; onRename: (note: string, name: string) => Promise<NoteImage>;
    onDelete: (note: string) => void; onSaveCategories: (note: string, draft: string) => Promise<NoteImage>;
    onSetImage: (note: string, url: string) => Promise<NoteImage>;
    onRemoveImage: (note: string) => Promise<NoteImage>; onChangePage: (page: number) => void; onOpenNote: (note: string) => void; onSaved: (name: string) => void;
  } = $props();
  let fileInput = $state<HTMLInputElement>();
  let editor = $state<{ name: string; info: NoteImage | undefined; needsReview: boolean } | null>(null);

  function openEditor(event: MouseEvent, name: string, info: NoteImage | undefined, needsReview: boolean) {
    (event.currentTarget as HTMLElement).closest('details')?.removeAttribute('open');
    editor = { name, info, needsReview };
  }

  async function closeEditor(name: string, saved = false) {
    editor = null;
    if (saved) onSaved(name);
    await tick();
    const trigger = document.getElementById(`note-actions-${encodeURIComponent(name)}`);
    (trigger ?? listElement)?.focus({ preventScroll: true });
  }

  function dismissNoteMenus(event: MouseEvent) {
    if (!(event.target instanceof Node)) return;
    for (const menu of listElement?.querySelectorAll<HTMLDetailsElement>('.note-menu[open]') ?? []) {
      if (!menu.contains(event.target)) menu.open = false;
    }
  }

  function closeNoteMenu(event: KeyboardEvent) {
    if (event.key !== 'Escape' || event.defaultPrevented || !(event.target instanceof Element)) return;
    const menu = event.target.closest<HTMLDetailsElement>('.note-menu[open]');
    if (!menu) return;
    event.preventDefault();
    menu.open = false;
    menu.querySelector('summary')?.focus();
  }

  function thumbnail(imageUrl: string, width = 64) {
    if (!imageUrl.startsWith('https://media.parfumo.com/notes_png/')) return imageUrl;
    const url = new URL(imageUrl); url.searchParams.set('width', String(width)); url.searchParams.set('aspect_ratio', '1:1'); return url.toString();
  }
</script>

<svelte:window onclick={dismissNoteMenus} onkeydown={closeNoteMenu} />

<div class="page-content">
  <div class="heading"><div><h1>Perfume notes</h1><p>See every note in your collection and give it an image.</p></div><div class="csv-actions"><button class="back-button" disabled={csvBusy} onclick={() => fileInput?.click()}><NavIcon name="import" size={18} /><span>Import CSV</span></button><button class="back-button" disabled={csvBusy} onclick={onExport}><NavIcon name="export" size={18} /><span>Export CSV</span></button><input type="file" accept=".csv,.xlsx,.xls,text/csv" bind:this={fileInput} onchange={onImport} hidden /></div></div>
  {#if notesNeedingReview.size || notesNeedReviewOnly}
    <div class="accord-review-banner" class:pending={notesNeedingReview.size > 0}>
      <div role="status">
        {#if notesNeedingReview.size}
          <strong>{notesNeedingReview.size} {notesNeedingReview.size === 1 ? 'note needs' : 'notes need'} accord normalization</strong>
          <p>These notes have missing or nonstandard categories.</p>
        {:else}
          <strong>All note categories are normalized</strong>
        {/if}
      </div>
      <button class="back-button" type="button" onclick={() => notesNeedReviewOnly = !notesNeedReviewOnly}>
        <NavIcon name="filter" size={16} />{notesNeedReviewOnly ? 'Show all notes' : 'Show notes to review'}
      </button>
    </div>
  {/if}
  {#if success}<div class="message success" role="status">{success}</div>{/if}{#if error}<div class="message error" role="alert">{error}</div>{/if}
  {#if csvReport?.kind === 'notes'}<div class="message import-result" role="status"><strong>Imported {csvReport.result.imported} {csvReport.result.imported === 1 ? 'note' : 'notes'}.</strong>{#if csvReport.result.duplicates.length}<p>Skipped {csvReport.result.duplicates.length} duplicate {csvReport.result.duplicates.length === 1 ? 'note' : 'notes'}:</p><ul>{#each csvReport.result.duplicates as duplicate}<li>{duplicate}</li>{/each}</ul>{/if}</div>{/if}
  <div class="parfumo-note-search">
    <form class="new-note-form" onsubmit={(event) => { event.preventDefault(); onCreate(); resultsOpen = false; }}><input aria-label={status?.connected ? "Search Parfumo or enter a note name" : "Note name"} role="combobox" aria-autocomplete="list" aria-expanded={resultsOpen && status?.connected && newNoteName.trim().length >= 2} aria-controls="parfumo-note-results" autocomplete="off" placeholder={status?.connected ? "Search Parfumo or enter a note name" : "Enter a note name"} disabled={savingResult} bind:value={newNoteName} onfocus={() => { resultsOpen = true; highlightedResult = -1; }} oninput={() => { resultsOpen = true; highlightedResult = -1; }} onkeydown={onResultKeydown} /><button type="submit" disabled={!newNoteName.trim() || savingResult}><NavIcon name="add" size={18} />Add note</button></form>
    {#if savingResult}<p class="parfumo-save-status" role="status"><span class="save-spinner" aria-hidden="true"></span>Saving note…</p>{/if}
    {#if status?.connected && newNoteName.trim().length >= 2 && resultsOpen}<div id="parfumo-note-results" class="parfumo-note-results" role="listbox" aria-label="Parfumo note results"><div class="suggestions-heading">Parfumo notes</div>{#if searching}<p>Searching Parfumo…</p>{:else if searchError}<p class="parfumo-result-error">{searchError}</p>{:else if results.length === 0}<p>No matching Parfumo notes.</p>{:else}{#each results as note, index}<button type="button" role="option" aria-selected={highlightedResult === index} class:highlighted={highlightedResult === index} tabindex="-1" disabled={savingResult} onclick={() => onSelectResult(note)}>{#if note.imageUrl}<img src={thumbnail(note.imageUrl)} alt="" loading="lazy" decoding="async" />{:else}<span class="parfumo-result-placeholder"><NavIcon name="notes" size={18} /></span>{/if}<span>{note.name}<small>Save Parfumo note</small></span></button>{/each}{/if}</div>{/if}
  </div>
  {#if !status?.connected}<p class="note-source-tip">Connect Parfumo in Settings to search its notes. You can still add a note by name.</p>{/if}
  <div class="library-toolbar note-library-toolbar">
    <div class="search-box"><NavIcon name="search" size={18} /><input aria-label="Search notes by name or category" placeholder="Search notes or categories…" bind:value={search} /></div>
    <ListingSortMenu label="Sort notes" bind:value={sort} defaultLabel="Needs review first" />
    <div class="note-toolbar-actions">
      <button type="button" disabled={!!refreshingMetadata} onclick={() => onRefreshMetadata('missing')}>{refreshingMetadata === 'missing' ? 'Filling metadata…' : 'Fill missing metadata'}</button>
      <button type="button" disabled={!!refreshingMetadata} onclick={() => onRefreshMetadata('existing')}>{refreshingMetadata === 'existing' ? 'Replacing categories…' : 'Replace categories from Fragrantica'}</button>
      <span>{visibleNotes.length} {visibleNotes.length === 1 ? 'note' : 'notes'}</span>
    </div>
  </div>
  {#if metadataProgress}
    <div class="note-metadata-progress">
      <p role="status">
        {#if metadataProgress.total === null}
          Preparing Fragrantica lookup…
        {:else}
          Checked {metadataProgress.checked} of {metadataProgress.total} notes · {metadataProgress.updated} updated{#if metadataProgress.failed} · {metadataProgress.failed} to retry{/if}
        {/if}
      </p>
      {#if metadataProgress.total !== 0}
        <progress aria-label="Fragrantica category lookup progress" max={metadataProgress.total ?? 1} value={metadataProgress.total === null ? undefined : metadataProgress.checked}></progress>
      {/if}
    </div>
  {/if}
  {#if visibleNotes.length === 0}
    <div class="empty-state">
      <div class="empty-icon"><NavIcon name="notes" size={48} /></div>
      {#if !notes.length}
        <h2>No notes in your collection yet</h2><p>Add a note above, or add notes to a fragrance.</p>
        <button class="primary-button" onclick={onStartFragrance}>Add a fragrance</button>
      {:else if notesNeedReviewOnly && !notesNeedingReview.size}
        <h2>No notes left to review</h2>
      {:else}
        <h2>No matching notes</h2><p>Try another search term.</p>
      {/if}
    </div>
  {:else}
    <div class="notes-grid" role="group" aria-label="Notes on this page" tabindex="-1" bind:this={listElement}>
      {#each pagedNotes as note (note)}
        {@const info = notesByName.get(note.toLocaleLowerCase())}
        {@const usageCount = info?.usageCount ?? 0}
        {@const categories = info?.categories ?? []}
        {@const needsReview = notesNeedingReview.has(note)}
        <article class="note-card">
          {#if needsReview}<span class="accord-review-tag">Needs review</span>{/if}
          <details class="note-menu">
            <summary id={`note-actions-${encodeURIComponent(note)}`} aria-label={`Actions for ${note}`}><NavIcon name="more" size={18} /></summary>
            <div class="note-menu-panel">
              <button type="button" aria-haspopup="dialog" onclick={(event) => openEditor(event, note, info, needsReview)}>
                <NavIcon name="edit" size={17} />Edit note
              </button>
              {#if info?.parfumoUrl}
                <a href={info.parfumoUrl} target="_blank" rel="noreferrer"><NavIcon name="external" size={17} />View on Parfumo</a>
              {/if}
              <button type="button" class="delete-action" onclick={(event) => {
                event.currentTarget.closest('details')?.removeAttribute('open');
                onDelete(note);
              }}><NavIcon name="trash" size={17} />Delete note</button>
            </div>
          </details>
          <div class="note-portrait" class:missing-portrait={!info?.imageUrl}>
            {#if info?.imageUrl}
              <AsyncImage src={thumbnail(info.imageUrl, 320)} alt="" fallback="notes" loading="lazy" />
            {:else}
              <NavIcon name="notes" size={48} />
            {/if}
          </div>
          <div class="note-card-body">
            <h2><button class="note-open" type="button" id={`open-note-${encodeURIComponent(note)}`} onclick={() => onOpenNote(note)}>{note}</button></h2>
            <p>{usageCount} {usageCount === 1 ? 'fragrance' : 'fragrances'} <NavIcon name="chevron-right" size={14} /></p>
            <div class="note-categories" aria-label="Note categories">
              {#each categories.slice(0, 2) as category}<span title={category}>{category}</span>{/each}
              {#if categories.length > 2}<span class="category-overflow" aria-label={`${categories.length - 2} more categories`}>+{categories.length - 2}</span>{/if}
            </div>
          </div>
        </article>
      {/each}
    </div>
    {#if pageCount > 1}<nav class="pagination" aria-label="Perfume notes pagination"><span>Showing {(page - 1) * pageSize + 1} to {Math.min(page * pageSize, visibleNotes.length)} of {visibleNotes.length}</span><div><button type="button" disabled={page === 1} onclick={() => onChangePage(page - 1)}>Previous</button><span aria-live="polite">Page {page} of {pageCount}</span><button type="button" disabled={page === pageCount} onclick={() => onChangePage(page + 1)}>Next</button></div></nav>{/if}
  {/if}
</div>

{#if editor}
  <NoteEditDialog
    note={editor.name} info={editor.info} needsReview={editor.needsReview}
    {onRename} {onSaveCategories} {onSetImage} {onRemoveImage} onClose={closeEditor}
  />
{/if}

<style>
  .note-library-toolbar { flex-wrap: wrap; }
  .accord-review-banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-xs) var(--space-md);
    margin-bottom: var(--space-lg);
    padding: var(--space-sm) var(--space-md);
    border: 1px solid var(--color-rule);
    border-radius: var(--radius-card);
    background: var(--glass-panel);
  }
  .accord-review-banner.pending {
    border-color: color-mix(in oklab, var(--color-error) 40%, var(--color-rule));
    background: var(--color-error-wash);
  }
  .accord-review-banner p { color: var(--color-ink-2); font-size: var(--text-sm); }
  .accord-review-tag {
    position: absolute;
    z-index: 1;
    inset: var(--space-sm) auto auto var(--space-xs);
    padding: var(--space-2xs) var(--space-xs);
    border-radius: var(--radius-pill);
    background: var(--color-error-wash);
    color: var(--color-ink);
    font-size: var(--text-xs);
    font-weight: 650;
    pointer-events: none;
  }
  .note-toolbar-actions { flex-wrap: wrap; }
  .note-toolbar-actions > span { margin-inline-start: auto; font-variant-numeric: tabular-nums; }
  .new-note-form { display: grid; grid-template-columns: minmax(0, 1fr) auto; margin-bottom: var(--space-xs); }
  .new-note-form > button { padding-inline: var(--space-sm); }
  .note-source-tip { margin-bottom: var(--space-md); }
  .note-metadata-progress { display: grid; gap: var(--space-xs); margin-bottom: var(--space-md); }
  .note-metadata-progress p { margin: 0; color: var(--color-muted); font-size: var(--text-sm); }
  .note-metadata-progress progress { width: 100%; height: var(--space-xs); accent-color: var(--color-accent); }

  .notes-grid {
    --portrait-size: clamp(140px, 12vw, 158px);
    --note-control: var(--glass-surface);
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 248px), 1fr));
    align-items: start;
    gap: var(--space-md);
  }

  .notes-grid .note-card {
    position: relative;
    z-index: 0;
    margin-top: var(--space-lg);
    padding: 0 var(--space-sm) var(--space-sm);
  }

  .note-menu { position: absolute; z-index: 3; top: 14px; right: 14px; }
  .note-menu > summary { display: grid; place-items: center; width: 36px; height: 36px; border: 1px solid var(--glass-line); border-radius: var(--radius-pill); background: var(--note-control); box-shadow: var(--glass-button-shadow); color: var(--color-ink-2); cursor: pointer; list-style: none; }
  .note-menu > summary:hover, .note-menu[open] > summary { background: var(--glass-selection); }
  .note-menu > summary::-webkit-details-marker { display: none; }
  .note-menu-panel {
    position: absolute;
    top: calc(100% + var(--space-xs));
    inset-inline-end: 0;
    display: grid;
    width: max-content;
    min-width: 11rem;
    padding: var(--space-2xs);
    border: 1px solid var(--glass-line);
    border-radius: var(--radius-menu);
    background: var(--glass-sheen), var(--color-card);
    box-shadow: var(--glass-float);
  }

  .note-menu-panel :is(button, a) {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    min-height: 44px;
    padding: var(--space-xs) var(--space-sm);
    border: 0;
    border-radius: var(--radius-input);
    background: transparent;
    color: var(--color-ink);
    text-align: start;
    text-decoration: none;
    font-size: var(--text-sm);
    font-weight: 650;
  }

  .note-menu-panel :is(button, a):hover { background: var(--glass-selection); }
  .note-menu-panel .delete-action { color: var(--color-error); }
  .note-card:has(.note-menu[open]) { z-index: 4; }

  .note-portrait {
    position: relative;
    display: grid;
    place-items: center;
    width: var(--portrait-size);
    max-width: 100%;
    height: var(--portrait-size);
    margin: calc(-1 * var(--space-lg)) auto 0;
    overflow: visible;
    border: 0;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
    color: var(--color-muted);
  }

  .missing-portrait { min-height: 70px; height: calc(var(--portrait-size) - var(--space-lg)); margin-top: 0; }
  .missing-portrait :global(svg) {
    width: 48px;
    height: 48px;
    padding: var(--space-sm);
    border-radius: var(--radius-input);
    background: var(--glass-stage);
    color: var(--color-accent);
    box-shadow: var(--glass-polish);
  }

  .note-portrait :global(img) {
    display: block;
    width: auto;
    height: auto;
    max-width: 100%;
    max-height: var(--portrait-size);
    object-fit: contain;
    filter: drop-shadow(0 8px 10px color-mix(in oklab, var(--color-shadow) 55%, transparent));
  }

  .notes-grid .note-card-body { display: grid; grid-template-rows: minmax(2.3em, auto) 1.25em 38px; align-content: start; padding: var(--space-xs) 0 0; text-align: center; }
  .notes-grid .note-card-body h2 { display: -webkit-box; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; font-size: clamp(1.2rem, 1.8vw, 1.5rem); line-height: 1.15; overflow-wrap: anywhere; }
  .notes-grid .note-card-body p { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .note-card-body p :global(svg) { vertical-align: -3px; }
  .note-open { padding: 0; border: 0; background: transparent; color: inherit; font: inherit; cursor: pointer; }
  .note-open::after { content: ''; position: absolute; inset: 0; border-radius: inherit; }
  .note-open:is(:hover, :focus-visible) { text-decoration: underline; text-underline-offset: .15em; }
  .note-open:focus-visible::after { outline: 2px solid var(--color-focus); outline-offset: 4px; }
  .note-categories { display: flex; flex-wrap: nowrap; align-items: flex-start; justify-content: center; gap: 6px; min-width: 0; margin-top: var(--space-2xs); overflow: visible; }
  .notes-grid .note-categories span {
    display: inline-block;
    flex: 0 1 auto;
    min-width: 0;
    max-width: min(42%, 120px);
    overflow: hidden;
    padding: 4px 10px;
    border-color: var(--glass-rim);
    border-radius: var(--radius-pill);
    background: color-mix(in oklab, var(--color-card) 34%, transparent);
    color: var(--color-ink-2);
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-xs);
    font-weight: 600;
  }
  .notes-grid .note-categories .category-overflow {
    flex: 0 0 auto;
    max-width: none;
    background: color-mix(in oklab, var(--color-card) 54%, transparent);
  }

  @media (pointer: coarse) {
    .note-menu > summary { width: 44px; height: 44px; }
  }
</style>
