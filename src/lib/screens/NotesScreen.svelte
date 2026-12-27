<script lang="ts">
  import ListingSortMenu from '$lib/ListingSortMenu.svelte';
  import type { ListingSort } from '$lib/date-sort';
  import { tick } from 'svelte';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import { backend, type CategorySuggestion, type CsvImportReport, type NoteImage, type NoteMetadataProgress, type ParfumoNote, type ParfumoStatus } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';

  let {
    notes, visibleNotes, pagedNotes, notesByName, page, pageCount, pageSize,
    notesNeedingReview, notesNeedReviewOnly = $bindable(),
    search = $bindable(), sort = $bindable(), newNoteName = $bindable(), results, resultsOpen = $bindable(),
    highlightedResult = $bindable(), searching, searchError, savingResult, status,
    editingNote = $bindable(), editedNoteName = $bindable(), savingImage,
    imageDrafts = $bindable(), editingCategories = $bindable(), categoryDraft = $bindable(),
    refreshingMetadata, metadataProgress, success, error, csvReport, csvBusy, listElement = $bindable(),
    onImport, onExport, onCreate, onResultKeydown, onSelectResult, onRefreshMetadata,
    onStartFragrance, onRename, onDelete, onSaveCategories, onSetImage, onRemoveImage, onChangePage, onOpenNote
  }: {
    notes: string[]; visibleNotes: string[]; pagedNotes: string[]; notesByName: Map<string, NoteImage>;
    notesNeedingReview: Set<string>; notesNeedReviewOnly: boolean;
    page: number; pageCount: number; pageSize: number; search: string; sort: ListingSort; newNoteName: string;
    results: ParfumoNote[]; resultsOpen: boolean; highlightedResult: number; searching: boolean;
    searchError: string; savingResult: boolean; status: ParfumoStatus | null;
    editingNote: string; editedNoteName: string; savingImage: string; imageDrafts: Record<string, string>;
    editingCategories: string; categoryDraft: string; refreshingMetadata: 'missing' | 'existing' | null; success: string; error: string;
    metadataProgress: NoteMetadataProgress | null;
    csvReport: { kind: 'fragrances' | 'notes'; result: CsvImportReport } | null; csvBusy: boolean;
    listElement: HTMLDivElement | undefined; onImport: (event: Event) => void; onExport: () => void;
    onCreate: () => void; onResultKeydown: (event: KeyboardEvent) => void; onSelectResult: (note: ParfumoNote) => void;
    onRefreshMetadata: (scope: 'missing' | 'existing') => void; onStartFragrance: () => void; onRename: (note: string) => void;
    onDelete: (note: string) => void; onSaveCategories: (note: string) => void; onSetImage: (note: string) => void;
    onRemoveImage: (note: string) => void; onChangePage: (page: number) => void; onOpenNote: (note: string) => void;
  } = $props();
  let fileInput = $state<HTMLInputElement>();
  let categoryInput = $state<HTMLInputElement>();
  let categoryCaret = $state(0);
  let categoryHasFocus = $state(false);
  let categorySuggestionsOpen = $state(false);
  let categorySuggestions = $state<CategorySuggestion[]>([]);
  let highlightedCategoryIndex = $state(-1);
  const showCategorySuggestions = $derived(categorySuggestionsOpen && categorySuggestions.length > 0);
  const categorySuggestionsId = $props.id();

  $effect(() => {
    if (!editingCategories || !categoryHasFocus) return;
    const note = editingCategories;
    const draft = categoryDraft;
    const caret = categoryCaret;
    categorySuggestions = [];
    highlightedCategoryIndex = -1;
    let current = true;
    const timer = setTimeout(async () => {
      try {
        const suggestions = await backend.suggestNoteCategories(note, draft, caret);
        if (current) categorySuggestions = suggestions;
      } catch {
        // The field still accepts manual input if suggestions cannot be loaded.
      }
    }, 80);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  function closeCategorySuggestions() {
    categorySuggestionsOpen = false;
    highlightedCategoryIndex = -1;
  }

  function trackCategory(input: HTMLInputElement, open = false) {
    const caret = input.selectionStart ?? input.value.length;
    if (open || caret !== categoryCaret) {
      categoryCaret = caret;
      categorySuggestionsOpen = true;
      highlightedCategoryIndex = -1;
    }
  }

  async function editCategories(note: string, categories: string[]) {
    closeCategorySuggestions();
    editingCategories = note;
    categoryDraft = categories.join(', ');
    await tick();
    categoryInput?.setSelectionRange(categoryDraft.length, categoryDraft.length);
    categoryInput?.focus();
  }

  async function selectCategory(suggestion: CategorySuggestion) {
    categoryDraft = suggestion.draft;
    categoryCaret = suggestion.caret;
    closeCategorySuggestions();
    await tick();
    categoryInput?.setSelectionRange(suggestion.caret, suggestion.caret);
  }

  function handleCategoryKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    const count = categorySuggestions.length;
    if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && count) {
      event.preventDefault();
      categorySuggestionsOpen = true;
      highlightedCategoryIndex = event.key === 'ArrowDown'
        ? (highlightedCategoryIndex + 1) % count
        : highlightedCategoryIndex <= 0 ? count - 1 : highlightedCategoryIndex - 1;
    } else if (event.key === 'Enter' && showCategorySuggestions) {
      const category = categorySuggestions[highlightedCategoryIndex];
      if (category) {
        event.preventDefault();
        void selectCategory(category);
      }
    } else if (event.key === 'Escape' && categorySuggestionsOpen) {
      event.preventDefault();
      closeCategorySuggestions();
    }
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
        {@const imageDraft = imageDrafts[note] ?? ''}
        {@const imageFieldId = `${categorySuggestionsId}-image-${encodeURIComponent(note)}`}
        <article class="note-card">
          {#if needsReview}<span class="accord-review-tag">Needs review</span>{/if}
          <details class="note-menu">
            <summary aria-label={`Actions for ${note}`}><NavIcon name="more" size={18} /></summary>
            <div class="note-menu-panel">
              <div class="note-actions">
                {#if info?.parfumoUrl}<a class="source-action" href={info.parfumoUrl} target="_blank" rel="noreferrer">View on Parfumo <NavIcon name="external" size={14} /></a>{/if}
                <button type="button" aria-expanded={editingNote === note} onclick={() => { editingCategories = ''; editingNote = editingNote === note ? '' : note; editedNoteName = note; }}>Rename</button>
                <button type="button" aria-expanded={editingCategories === note} onclick={() => { if (editingCategories === note) editingCategories = ''; else { editingNote = ''; void editCategories(note, info?.categories ?? []); } }}>Edit categories</button>
                <button type="button" onclick={() => document.getElementById(imageFieldId)?.focus()}>Image link</button>
              </div>
              {#if editingNote === note}
                <form class="rename-note-form" onsubmit={(event) => { event.preventDefault(); onRename(note); }}><input class="text-input" aria-label={`Rename ${note}`} bind:value={editedNoteName} /><button type="submit" disabled={!editedNoteName.trim()}>Save</button><button type="button" onclick={() => editingNote = ''}>Cancel</button></form>
              {/if}
              {#if editingCategories === note}
                <form class="note-category-form" onsubmit={(event) => { event.preventDefault(); onSaveCategories(note); }}>
                  <label for={`${categorySuggestionsId}-field`}>Categories, separated by commas</label>
                  {#if needsReview}<p class="review-edit-hint">Use standard categories such as Citrus, Woody, or Musky.</p>{/if}
                  <div class="note-input-wrap"><input class="text-input" id={`${categorySuggestionsId}-field`} role="combobox" aria-autocomplete="list" aria-expanded={showCategorySuggestions} aria-controls={showCategorySuggestions ? categorySuggestionsId : undefined} aria-activedescendant={showCategorySuggestions && categorySuggestions[highlightedCategoryIndex] ? `${categorySuggestionsId}-${highlightedCategoryIndex}` : undefined} autocomplete="off" bind:this={categoryInput} bind:value={categoryDraft} placeholder="Fruits, Green notes" onfocus={(event) => { categoryHasFocus = true; trackCategory(event.currentTarget, true); }} oninput={(event) => trackCategory(event.currentTarget, true)} onclick={(event) => trackCategory(event.currentTarget, true)} onselect={(event) => trackCategory(event.currentTarget)} onkeyup={(event) => trackCategory(event.currentTarget)} onblur={() => { categoryHasFocus = false; closeCategorySuggestions(); }} onkeydown={handleCategoryKeydown} />
                    {#if showCategorySuggestions}<div id={categorySuggestionsId} class="note-suggestions" role="listbox" aria-label="Saved categories">{#each categorySuggestions as category, index (category.label)}<button type="button" id={`${categorySuggestionsId}-${index}`} role="option" aria-selected={highlightedCategoryIndex === index} class:highlighted={highlightedCategoryIndex === index} tabindex="-1" onpointerdown={(event) => event.preventDefault()} onclick={() => selectCategory(category)}>{category.label}</button>{/each}</div>{/if}</div>
                  <div><button type="submit">Save categories</button><button type="button" onclick={() => editingCategories = ''}>Cancel</button></div>
                </form>
              {/if}
              <form class="image-link-form" aria-busy={savingImage === note} onsubmit={(event) => { event.preventDefault(); onSetImage(note); }}><label for={imageFieldId}>Image link</label><div class="image-link-field"><input id={imageFieldId} type="url" placeholder={info?.imageUrl || 'https://example.com/note.jpg'} value={imageDraft} disabled={savingImage === note} oninput={(event) => imageDrafts[note] = event.currentTarget.value} /><button type="submit" aria-label="Save image link" title="Save image link" disabled={!!savingImage || !imageDraft.trim()}><NavIcon name="check" size={17} /></button><button type="button" aria-label={imageDraft ? 'Clear image link draft' : 'Remove image link'} title={imageDraft ? 'Clear image link draft' : 'Remove image link'} disabled={!!savingImage || (!imageDraft && !info?.imageUrl)} onclick={() => { if (imageDraft) imageDrafts[note] = ''; else onRemoveImage(note); }}><NavIcon name="close" size={17} /></button></div><p class="image-link-tip">Image tip: When adding a note image link, try Parfumo first if it has a suitable photo; its images are often clearer than Fragrantica’s.</p></form>
              <button type="button" class="delete-action" onclick={() => onDelete(note)}>Delete note</button>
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
  .review-edit-hint { color: var(--color-muted); font-size: var(--text-xs); }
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
    top: calc(100% + 8px);
    right: 0;
    display: grid;
    gap: 7px;
    width: min(232px, calc(100vw - 48px));
    padding: 11px;
    border: 1px solid var(--glass-line);
    border-radius: var(--radius-menu);
    background: var(--glass-sheen), var(--color-card);
    box-shadow: var(--glass-float);
    text-align: left;
  }
  .note-menu-panel .note-actions { display: grid; gap: 4px; margin: 0; }
  .note-menu-panel .note-actions :is(button, a), .note-menu-panel > .delete-action { display: block; width: 100%; padding: 9px 11px; border: 1px solid color-mix(in oklab, var(--glass-rim) 40%, transparent); border-radius: 13px; background: color-mix(in oklab, var(--color-card) 28%, transparent); box-shadow: inset 0 1px 0 color-mix(in oklab, white 24%, transparent); color: var(--color-ink); text-align: left; text-decoration: none; font-size: var(--text-sm); font-weight: 650; backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px); }
  .note-menu-panel .note-actions :is(button, a):hover, .note-menu-panel > .delete-action:hover { border-color: var(--glass-rim); }
  .note-menu-panel .delete-action { color: var(--color-error) !important; }
  .note-menu-panel .note-actions a { display: flex; align-items: center; justify-content: space-between; gap: var(--space-xs); }
  .image-link-tip { color: var(--color-muted); font-size: var(--text-xs); }

  .note-card:has(.note-suggestions), .note-card:has(.note-menu[open]) { z-index: 4; }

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

  .note-actions {
    display: flex;
    justify-content: space-evenly;
    gap: var(--space-2xs);
    margin-top: var(--space-md);
  }

  .note-actions :is(button, a) {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding: 0;
    border: 0;
    border-radius: var(--radius-input);
    background: transparent;
    color: var(--color-ink-2);
    text-align: center;
    text-decoration: none;
    font-size: .6875rem;
    font-weight: 650;
    line-height: 1.15;
    overflow-wrap: anywhere;
  }

  .image-link-field button {
    display: grid;
    place-items: center;
    border: 1px solid var(--glass-rim);
    border-radius: 50%;
    background: var(--note-control);
    box-shadow: var(--glass-polish);
  }

  .image-link-field button:hover:not(:disabled) { border-color: currentColor; }

  .rename-note-form, .note-category-form {
    margin-top: var(--space-md);
    text-align: left;
  }

  .image-link-form {
    display: grid;
    gap: 6px;
    margin-top: var(--space-md);
    text-align: left;
  }

  .image-link-form label {
    padding-inline: var(--space-sm);
    color: var(--color-ink-2);
    font-size: var(--text-xs);
    font-weight: 650;
  }

  .image-link-field {
    display: flex;
    align-items: center;
    gap: 4px;
    min-height: 44px;
    padding: 3px;
    border: 1px solid var(--glass-rim);
    border-radius: var(--radius-pill);
    background: color-mix(in oklab, var(--note-control) 45%, transparent);
    box-shadow: inset 0 2px 6px var(--color-shadow);
  }

  .image-link-field input {
    flex: 1;
    width: 0;
    min-width: 0;
    min-height: 36px;
    padding: 0 0 0 var(--space-sm);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-ink);
    font-size: var(--text-xs);
    text-overflow: ellipsis;
  }

  .image-link-field button { flex: 0 0 36px; height: 36px; padding: 0; color: var(--color-ink); }
  .image-link-field button:disabled { opacity: .45; }

  @media (pointer: coarse) {
    .note-menu > summary { width: 44px; height: 44px; }
    .image-link-field button { flex-basis: 44px; height: 44px; }
  }

  @media (forced-colors: active) {
    .notes-grid .note-card, .image-link-field, .image-link-field button {
      border-color: CanvasText;
    }
  }

  .note-suggestions button {
    padding: var(--space-xs);
    font-size: var(--text-sm);
    text-decoration: none;
    overflow-wrap: anywhere;
  }
</style>
