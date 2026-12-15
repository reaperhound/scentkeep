<script lang="ts">
  import { tick } from 'svelte';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import { backend, type CategorySuggestion, type CsvImportReport, type NoteImage, type ParfumoNote, type ParfumoStatus } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';

  let {
    notes, visibleNotes, pagedNotes, notesByName, page, pageCount, pageSize,
    search = $bindable(), newNoteName = $bindable(), results, resultsOpen = $bindable(),
    highlightedResult = $bindable(), searching, searchError, savingResult, status,
    editingNote = $bindable(), editedNoteName = $bindable(), savingImage,
    imageDrafts = $bindable(), editingCategories = $bindable(), categoryDraft = $bindable(),
    refreshingMetadata, success, error, csvReport, csvBusy, listElement = $bindable(),
    onImport, onExport, onCreate, onResultKeydown, onSelectResult, onRefreshMetadata,
    onStartFragrance, onRename, onDelete, onSaveCategories, onSetImage, onRemoveImage, onChangePage
  }: {
    notes: string[]; visibleNotes: string[]; pagedNotes: string[]; notesByName: Map<string, NoteImage>;
    page: number; pageCount: number; pageSize: number; search: string; newNoteName: string;
    results: ParfumoNote[]; resultsOpen: boolean; highlightedResult: number; searching: boolean;
    searchError: string; savingResult: boolean; status: ParfumoStatus | null;
    editingNote: string; editedNoteName: string; savingImage: string; imageDrafts: Record<string, string>;
    editingCategories: string; categoryDraft: string; refreshingMetadata: boolean; success: string; error: string;
    csvReport: { kind: 'fragrances' | 'notes'; result: CsvImportReport } | null; csvBusy: boolean;
    listElement: HTMLDivElement | undefined; onImport: (event: Event) => void; onExport: () => void;
    onCreate: () => void; onResultKeydown: (event: KeyboardEvent) => void; onSelectResult: (note: ParfumoNote) => void;
    onRefreshMetadata: () => void; onStartFragrance: () => void; onRename: (note: string) => void;
    onDelete: (note: string) => void; onSaveCategories: (note: string) => void; onSetImage: (note: string) => void;
    onRemoveImage: (note: string) => void; onChangePage: (page: number) => void;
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

  function thumbnail(imageUrl: string, width = 64) {
    if (!imageUrl.startsWith('https://media.parfumo.com/notes_png/')) return imageUrl;
    const url = new URL(imageUrl); url.searchParams.set('width', String(width)); url.searchParams.set('aspect_ratio', '1:1'); return url.toString();
  }
</script>

<div class="page-content">
  <div class="heading"><div><h1>Perfume notes</h1><p>See every note in your collection and give it an image.</p><p class="note-source-tip">Image tip: When adding a note image link, try Parfumo first if it has a suitable photo; its images are often clearer than Fragrantica’s.</p></div><div class="csv-actions"><button class="back-button" disabled={csvBusy} onclick={() => fileInput?.click()}><NavIcon name="import" size={18} /><span>Import CSV</span></button><button class="back-button" disabled={csvBusy} onclick={onExport}><NavIcon name="export" size={18} /><span>Export CSV</span></button><input type="file" accept=".csv,.xlsx,.xls,text/csv" bind:this={fileInput} onchange={onImport} hidden /></div></div>
  {#if success}<div class="message success" role="status">{success}</div>{/if}{#if error}<div class="message error" role="alert">{error}</div>{/if}
  {#if csvReport?.kind === 'notes'}<div class="message import-result" role="status"><strong>Imported {csvReport.result.imported} {csvReport.result.imported === 1 ? 'note' : 'notes'}.</strong>{#if csvReport.result.duplicates.length}<p>Skipped {csvReport.result.duplicates.length} duplicate {csvReport.result.duplicates.length === 1 ? 'note' : 'notes'}:</p><ul>{#each csvReport.result.duplicates as duplicate}<li>{duplicate}</li>{/each}</ul>{/if}</div>{/if}
  <div class="parfumo-note-search">
    <form class="new-note-form" onsubmit={(event) => { event.preventDefault(); onCreate(); resultsOpen = false; }}><input aria-label="Search Parfumo or enter a note name" role="combobox" aria-autocomplete="list" aria-expanded={resultsOpen && status?.connected && newNoteName.trim().length >= 2} aria-controls="parfumo-note-results" autocomplete="off" placeholder="Search Parfumo notes or add your own..." disabled={savingResult} bind:value={newNoteName} onfocus={() => { resultsOpen = true; highlightedResult = -1; }} oninput={() => { resultsOpen = true; highlightedResult = -1; }} onkeydown={onResultKeydown} /><button type="submit" disabled={!newNoteName.trim() || savingResult}><NavIcon name="add" size={18} />Add note</button></form>
    {#if savingResult}<p class="parfumo-save-status" role="status"><span class="save-spinner" aria-hidden="true"></span>Saving note…</p>{/if}
    {#if status?.connected && newNoteName.trim().length >= 2 && resultsOpen}<div id="parfumo-note-results" class="parfumo-note-results" role="listbox" aria-label="Parfumo note results"><div class="suggestions-heading">Parfumo notes</div>{#if searching}<p>Searching Parfumo…</p>{:else if searchError}<p class="parfumo-result-error">{searchError}</p>{:else if results.length === 0}<p>No matching Parfumo notes.</p>{:else}{#each results as note, index}<button type="button" role="option" aria-selected={highlightedResult === index} class:highlighted={highlightedResult === index} tabindex="-1" disabled={savingResult} onclick={() => onSelectResult(note)}>{#if note.imageUrl}<img src={thumbnail(note.imageUrl)} alt="" loading="lazy" decoding="async" />{:else}<span class="parfumo-result-placeholder"><NavIcon name="notes" size={18} /></span>{/if}<span>{note.name}<small>Save Parfumo note</small></span></button>{/each}{/if}</div>{/if}
  </div>
  {#if !status?.connected}<p class="note-source-tip">Connect Parfumo in Settings to search its notes. You can still add a note by name.</p>{/if}
  <div class="library-toolbar"><div class="search-box"><NavIcon name="search" size={18} /><input aria-label="Search notes" placeholder="Search perfume notes..." bind:value={search} /></div><div class="note-toolbar-actions">{#if status?.connected}<button type="button" disabled={refreshingMetadata} onclick={onRefreshMetadata}>{refreshingMetadata ? 'Filling metadata…' : 'Fill missing metadata'}</button>{/if}<span>{visibleNotes.length} {visibleNotes.length === 1 ? 'note' : 'notes'}</span></div></div>
  {#if visibleNotes.length === 0}
    <div class="empty-state"><div class="empty-icon"><NavIcon name="notes" size={48} /></div><h2>{notes.length === 0 ? 'No notes in your collection yet' : 'No notes found'}</h2><p>{notes.length === 0 ? 'Add a note above, or add notes to a fragrance.' : 'Try another search term.'}</p>{#if notes.length === 0}<button class="primary-button" onclick={onStartFragrance}>Add a fragrance</button>{/if}</div>
  {:else}
    <div class="notes-grid" bind:this={listElement}>
      {#each pagedNotes as note (note)}
        {@const info = notesByName.get(note.toLocaleLowerCase())}
        {@const usageCount = info?.usageCount ?? 0}
        {@const categories = info?.categories ?? []}
        {@const imageDraft = imageDrafts[note] ?? ''}
        {@const imageFieldId = `${categorySuggestionsId}-image-${encodeURIComponent(note)}`}
        <article class="note-card">
          <details class="note-menu">
            <summary aria-label={`Actions for ${note}`}><span aria-hidden="true">···</span></summary>
            <div class="note-menu-panel">
              <div class="note-actions">
                {#if info?.parfumoUrl}<a class="source-action" href={info.parfumoUrl} target="_blank" rel="noreferrer">View on Parfumo ↗</a>{/if}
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
                  <div class="note-input-wrap"><input class="text-input" id={`${categorySuggestionsId}-field`} role="combobox" aria-autocomplete="list" aria-expanded={showCategorySuggestions} aria-controls={showCategorySuggestions ? categorySuggestionsId : undefined} aria-activedescendant={showCategorySuggestions && categorySuggestions[highlightedCategoryIndex] ? `${categorySuggestionsId}-${highlightedCategoryIndex}` : undefined} autocomplete="off" bind:this={categoryInput} bind:value={categoryDraft} placeholder="Fruits, Green notes" onfocus={(event) => { categoryHasFocus = true; trackCategory(event.currentTarget, true); }} oninput={(event) => trackCategory(event.currentTarget, true)} onclick={(event) => trackCategory(event.currentTarget, true)} onselect={(event) => trackCategory(event.currentTarget)} onkeyup={(event) => trackCategory(event.currentTarget)} onblur={() => { categoryHasFocus = false; closeCategorySuggestions(); }} onkeydown={handleCategoryKeydown} />
                    {#if showCategorySuggestions}<div id={categorySuggestionsId} class="note-suggestions" role="listbox" aria-label="Saved categories">{#each categorySuggestions as category, index (category.label)}<button type="button" id={`${categorySuggestionsId}-${index}`} role="option" aria-selected={highlightedCategoryIndex === index} class:highlighted={highlightedCategoryIndex === index} tabindex="-1" onpointerdown={(event) => event.preventDefault()} onclick={() => selectCategory(category)}>{category.label}</button>{/each}</div>{/if}</div>
                  <div><button type="submit">Save categories</button><button type="button" onclick={() => editingCategories = ''}>Cancel</button></div>
                </form>
              {/if}
              <form class="image-link-form" aria-busy={savingImage === note} onsubmit={(event) => { event.preventDefault(); onSetImage(note); }}><label for={imageFieldId}>Image link</label><div class="image-link-field"><input id={imageFieldId} type="url" placeholder={info?.imageUrl || 'https://example.com/note.jpg'} value={imageDraft} disabled={savingImage === note} oninput={(event) => imageDrafts[note] = event.currentTarget.value} /><button type="submit" aria-label="Save image link" title="Save image link" disabled={!!savingImage || !imageDraft.trim()}><NavIcon name="check" size={17} /></button><button type="button" aria-label={imageDraft ? 'Clear image link draft' : 'Remove image link'} title={imageDraft ? 'Clear image link draft' : 'Remove image link'} disabled={!!savingImage || (!imageDraft && !info?.imageUrl)} onclick={() => { if (imageDraft) imageDrafts[note] = ''; else onRemoveImage(note); }}><NavIcon name="close" size={17} /></button></div></form>
              <button type="button" class="delete-action" onclick={() => onDelete(note)}>Delete note</button>
            </div>
          </details>
          <div class="note-portrait">
            {#if info?.imageUrl}
              <AsyncImage src={info.imageUrl} alt="" fallback="notes" loading="lazy" />
            {:else}
              <NavIcon name="notes" size={48} />
            {/if}
          </div>
          <div class="note-card-body">
            <h2>{note}</h2>
            <p>{usageCount} {usageCount === 1 ? 'fragrance' : 'fragrances'}</p>
            <div class="note-categories" aria-label="Note categories">
              {#each categories.slice(0, 2) as category}<span title={category}>{category}</span>{/each}
              {#if categories.length > 2}<span class="category-overflow" aria-label={`${categories.length - 2} more categories`}>+{categories.length - 2}</span>{/if}
            </div>
            <!-- Actions live in the card's overflow menu. -->
            <div class="note-actions" hidden>
              {#if info?.parfumoUrl}
                <a class="source-action" href={info.parfumoUrl} target="_blank" rel="noreferrer">
                  <span class="action-icon"><NavIcon name="external" size={18} /></span>
                  <span>View on Parfumo</span>
                </a>
              {/if}
              <button type="button" aria-expanded={editingCategories === note} onclick={() => {
                if (editingCategories === note) editingCategories = '';
                else {
                  editingNote = '';
                  void editCategories(note, info?.categories ?? []);
                }
              }}>
                <span class="action-icon"><NavIcon name="tag" size={18} /></span>
                <span>{info?.categories.length ? 'Edit categories' : 'Add categories'}</span>
              </button>
              <button type="button" aria-expanded={editingNote === note} onclick={() => {
                editingCategories = '';
                editingNote = editingNote === note ? '' : note;
                editedNoteName = note;
              }}>
                <span class="action-icon"><NavIcon name="edit" size={18} /></span>
                <span>Rename</span>
              </button>
              <button type="button" class="delete-action" onclick={() => onDelete(note)}>
                <span class="action-icon"><NavIcon name="trash" size={18} /></span>
                <span>Delete note</span>
              </button>
            </div>
            {#if editingNote === note}
              <form class="rename-note-form" onsubmit={(event) => { event.preventDefault(); onRename(note); }}>
                <input class="text-input" aria-label={`Rename ${note}`} bind:value={editedNoteName} />
                <button type="submit" disabled={!editedNoteName.trim()}>Save</button>
                <button type="button" onclick={() => editingNote = ''}>Cancel</button>
              </form>
            {/if}
            {#if editingCategories === note}
              <form class="note-category-form" onsubmit={(event) => { event.preventDefault(); onSaveCategories(note); }}>
                <label for={`${categorySuggestionsId}-field`}>Categories, separated by commas</label>
                <div class="note-input-wrap">
                  <input
                    class="text-input"
                    id={`${categorySuggestionsId}-field`}
                    role="combobox"
                    aria-autocomplete="list"
                    aria-expanded={showCategorySuggestions}
                    aria-controls={showCategorySuggestions ? categorySuggestionsId : undefined}
                    aria-activedescendant={showCategorySuggestions && categorySuggestions[highlightedCategoryIndex]
                      ? `${categorySuggestionsId}-${highlightedCategoryIndex}` : undefined}
                    autocomplete="off"
                    bind:this={categoryInput}
                    bind:value={categoryDraft}
                    placeholder="Fruits, Green notes"
                    onfocus={(event) => { categoryHasFocus = true; trackCategory(event.currentTarget, true); }}
                    oninput={(event) => trackCategory(event.currentTarget, true)}
                    onclick={(event) => trackCategory(event.currentTarget, true)}
                    onselect={(event) => trackCategory(event.currentTarget)}
                    onkeyup={(event) => trackCategory(event.currentTarget)}
                    onblur={() => { categoryHasFocus = false; closeCategorySuggestions(); }}
                    onkeydown={handleCategoryKeydown}
                  />
                  {#if showCategorySuggestions}
                    <div id={categorySuggestionsId} class="note-suggestions" role="listbox" aria-label="Saved categories">
                      {#each categorySuggestions as category, index (category.label)}
                        <button
                          type="button"
                          id={`${categorySuggestionsId}-${index}`}
                          role="option"
                          aria-selected={highlightedCategoryIndex === index}
                          class:highlighted={highlightedCategoryIndex === index}
                          tabindex="-1"
                          onpointerdown={(event) => event.preventDefault()}
                          onclick={() => selectCategory(category)}
                        >{category.label}</button>
                      {/each}
                    </div>
                  {/if}
                </div>
                <div><button type="submit">Save categories</button><button type="button" onclick={() => editingCategories = ''}>Cancel</button></div>
              </form>
            {/if}
            <form class="image-link-form" aria-busy={savingImage === note} onsubmit={(event) => { event.preventDefault(); onSetImage(note); }}>
              <label for={imageFieldId}>Image link</label>
              <div class="image-link-field">
                <input
                  id={imageFieldId}
                  type="url"
                  placeholder={info?.imageUrl || 'https://example.com/note.jpg'}
                  value={imageDraft}
                  disabled={savingImage === note}
                  oninput={(event) => imageDrafts[note] = event.currentTarget.value}
                />
                <button type="submit" aria-label="Save image link" title="Save image link" disabled={!!savingImage || !imageDraft.trim()}>
                  <NavIcon name="check" size={17} />
                </button>
                <button
                  type="button"
                  aria-label={imageDraft ? 'Clear image link draft' : 'Remove image link'}
                  title={imageDraft ? 'Clear image link draft' : 'Remove image link'}
                  disabled={!!savingImage || (!imageDraft && !info?.imageUrl)}
                  onclick={() => {
                    if (imageDraft) imageDrafts[note] = '';
                    else onRemoveImage(note);
                  }}
                ><NavIcon name="close" size={17} /></button>
              </div>
            </form>
          </div>
        </article>
      {/each}
    </div>
    {#if pageCount > 1}<nav class="pagination" aria-label="Perfume notes pagination"><span>Showing {(page - 1) * pageSize + 1} to {Math.min(page * pageSize, visibleNotes.length)} of {visibleNotes.length}</span><div><button type="button" disabled={page === 1} onclick={() => onChangePage(page - 1)}>Previous</button><span aria-live="polite">Page {page} of {pageCount}</span><button type="button" disabled={page === pageCount} onclick={() => onChangePage(page + 1)}>Next</button></div></nav>{/if}
  {/if}
</div>

<style>
  .notes-grid {
    --portrait-size: clamp(140px, 12vw, 158px);
    --note-cyan: color-mix(in oklab, var(--color-accord-5) 53%, var(--color-card));
    --note-lavender: color-mix(in oklab, var(--color-accord-4) 75%, var(--color-card));
    --note-pink: color-mix(in oklab, var(--color-accord-6) 57%, var(--color-card));
    --note-peach: color-mix(in oklab, var(--color-accord-3) 53%, var(--color-card));
    --note-control: color-mix(in oklab, var(--color-card) 84%, transparent);
    --note-source: var(--color-ink);
    --note-source-ink: var(--color-card);
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 248px), 1fr));
    align-items: start;
    gap: var(--space-lg);
  }

  .notes-grid .note-card {
    position: relative;
    z-index: 0;
    margin-top: calc(var(--portrait-size) / 2);
    padding: 0 clamp(12px, 1.2vw, 20px) var(--space-lg);
    border: 1px solid var(--glass-rim);
    border-radius: clamp(36px, 4.5vw, 58px);
    background: transparent;
    box-shadow: var(--glass-polish), 0 14px 34px color-mix(in oklab, var(--color-shadow) 16%, transparent);
    min-height: 230px;
  }

  .notes-grid .note-card::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    pointer-events: none;
    background:
      linear-gradient(163deg, color-mix(in oklab, var(--glass-highlight) 40%, transparent), transparent 70%),
      color-mix(in oklab, var(--color-card) 9%, transparent);
    -webkit-backdrop-filter: blur(20px) saturate(1.12);
    backdrop-filter: blur(20px) saturate(1.12);
  }

  .note-menu { position: absolute; z-index: 3; top: 14px; right: 14px; }
  .note-menu > summary { display: grid; place-items: center; width: 42px; height: 36px; border: 1px solid color-mix(in oklab, var(--glass-rim) 82%, white); border-radius: 999px; background: color-mix(in oklab, var(--color-card) 24%, transparent); box-shadow: inset 0 1px 0 color-mix(in oklab, white 50%, transparent), 0 4px 12px color-mix(in oklab, var(--color-shadow) 12%, transparent); backdrop-filter: blur(14px) saturate(1.35); -webkit-backdrop-filter: blur(14px) saturate(1.35); color: var(--color-ink-2); cursor: pointer; list-style: none; font-size: 1.15rem; font-weight: 800; }
  .note-menu > summary::-webkit-details-marker { display: none; }
  .note-menu-panel {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    display: grid;
    gap: 7px;
    width: min(260px, calc(100vw - 48px));
    padding: 11px;
    border: 1px solid color-mix(in oklab, var(--glass-rim) 78%, white);
    border-radius: 23px;
    background:
      linear-gradient(145deg, color-mix(in oklab, var(--glass-highlight) 35%, transparent), transparent 48%),
      color-mix(in oklab, var(--color-card) 74%, transparent);
    box-shadow: inset 0 1px 0 color-mix(in oklab, white 48%, transparent), 0 18px 42px color-mix(in oklab, var(--color-shadow) 24%, transparent);
    -webkit-backdrop-filter: blur(44px) saturate(1.1);
    backdrop-filter: blur(44px) saturate(1.1);
    text-align: left;
  }
  .note-menu-panel .note-actions { display: grid; gap: 4px; margin: 0; }
  .note-menu-panel .note-actions :is(button, a), .note-menu-panel > .delete-action { display: block; width: 100%; padding: 9px 11px; border: 1px solid color-mix(in oklab, var(--glass-rim) 40%, transparent); border-radius: 13px; background: color-mix(in oklab, var(--color-card) 28%, transparent); box-shadow: inset 0 1px 0 color-mix(in oklab, white 24%, transparent); color: var(--color-ink); text-align: left; text-decoration: none; font-size: var(--text-sm); font-weight: 650; backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px); }
  .note-menu-panel .note-actions :is(button, a):hover, .note-menu-panel > .delete-action:hover { border-color: var(--glass-rim); }
  .note-menu-panel .note-actions .action-icon { display: none; }
  .note-menu-panel .delete-action { color: var(--color-error) !important; }
  .note-card-body > :is(.note-actions, .rename-note-form, .note-category-form, .image-link-form) { display: none !important; }

  .note-card:has(.note-suggestions), .note-card:has(.note-menu[open]) { z-index: 4; }

  .note-portrait {
    position: relative;
    display: grid;
    place-items: center;
    width: var(--portrait-size);
    max-width: 100%;
    min-height: calc(var(--portrait-size) * .72);
    margin: calc(var(--portrait-size) / -2) auto 0;
    overflow: visible;
    border: 0;
    border-radius: 0;
    background: transparent;
    box-shadow: none;
    color: var(--color-muted);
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
  .notes-grid .note-card-body h2 { display: -webkit-box; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 2; font-size: clamp(1.2rem, 1.8vw, 1.5rem); line-height: 1.15; overflow-wrap: anywhere; }
  .notes-grid .note-card-body p { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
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

  .action-icon, .image-link-field button {
    display: grid;
    place-items: center;
    border: 1px solid var(--glass-rim);
    border-radius: 50%;
    background: var(--note-control);
    box-shadow: var(--glass-polish);
  }

  .action-icon { width: 44px; height: 44px; }
  .source-action .action-icon { background: var(--note-source); color: var(--note-source-ink); }
  .note-actions .delete-action { color: var(--color-error); }
  .delete-action .action-icon { background: color-mix(in oklab, var(--color-error) 10%, var(--note-control)); }
  .note-actions :is(button, a):hover .action-icon,
  .note-actions button[aria-expanded='true'] .action-icon,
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
    .image-link-field button { flex-basis: 44px; height: 44px; }
  }

  @media (forced-colors: active) {
    .notes-grid .note-card, .action-icon, .image-link-field, .image-link-field button {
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
