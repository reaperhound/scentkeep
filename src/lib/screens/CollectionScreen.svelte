<script lang="ts">
  import AsyncImage from '$lib/AsyncImage.svelte';
  import FragrancePriority from '$lib/FragrancePriority.svelte';
  import { tick } from 'svelte';
  import type { CsvImportReport, Fragrance, WebdavBackup } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';
  import SelectMenu from '$lib/SelectMenu.svelte';

  let {
    entries,
    activeShelf,
    brandsMode = false,
    filterShelf = $bindable(),
    collectionLoading,
    collectionError,
    onRetry,
    success,
    error,
    csvReport,
    csvBusy,
    webdavBackup,
    webdavSyncing,
    onSync,
    onImport,
    onExport,
    onAdd,
    onOpen,
    onEdit,
    onDelete,
    onChangePriority,
    onChangePicture,
    onCopyImage
  }: {
    entries: Fragrance[];
    activeShelf: 'Collection' | 'Wishlist' | 'Empties';
    brandsMode?: boolean;
    filterShelf: Fragrance['shelf'] | null;
    collectionLoading: boolean;
    collectionError: string;
    onRetry: () => void;
    success: string;
    error: string;
    csvReport: { kind: 'fragrances' | 'notes'; result: CsvImportReport } | null;
    csvBusy: boolean;
    webdavBackup: WebdavBackup | null;
    webdavSyncing: boolean;
    onSync: () => void;
    onImport: (event: Event) => void;
    onExport: () => void;
    onAdd: () => void;
    onOpen: (item: Fragrance) => void;
    onEdit: (item: Fragrance) => void;
    onDelete: (item: Fragrance) => void;
    onChangePriority: (id: number, priority?: number) => Promise<string | null>;
    onChangePicture: (item: Fragrance, imageUrl: string) => Promise<void>;
    onCopyImage?: (id: number) => void;
  } = $props();

  let pageSize = $state(12);
  let pictureId = $state<number | null>(null);
  let pictureUrl = $state('');
  let pictureError = $state('');
  let pictureSaving = $state(false);
  let pictureInput = $state<HTMLInputElement>();
  let pictureTrigger: HTMLButtonElement | undefined;

  async function changePicture(item: Fragrance) {
    pictureTrigger = menuTrigger;
    openMenuId = null;
    pictureId = item.id ?? null;
    pictureUrl = item.imageUrl;
    pictureError = '';
    await tick();
    pictureInput?.focus();
  }

  async function closePicture() {
    pictureId = null;
    await tick();
    pictureTrigger?.focus();
  }

  async function savePicture(item: Fragrance) {
    if (pictureSaving) return;
    pictureSaving = true;
    pictureError = '';
    try {
      await onChangePicture(item, pictureUrl.trim());
      await closePicture();
    } catch (cause) { pictureError = String(cause); }
    finally { pictureSaving = false; }
  }
  let selectedBrand = $state('');
  const brandKey = (brand: string) => brand.trim().toLocaleLowerCase();
  const brands = $derived.by(() => {
    const grouped = new Map<string, { key: string; name: string; count: number }>();
    for (const item of entries) {
      const key = brandKey(item.brand);
      if (!key) continue;
      const brand = grouped.get(key);
      if (brand) brand.count += 1;
      else grouped.set(key, { key, name: item.brand.trim(), count: 1 });
    }
    return [...grouped.values()].sort((a, b) => titleCollator.compare(a.name, b.name));
  });
  const brandEntries = $derived(brandsMode
    ? entries.filter((item) => brandKey(item.brand) && (!selectedBrand || brandKey(item.brand) === selectedBrand))
    : entries);
  $effect(() => {
    if (selectedBrand && !brands.some((brand) => brand.key === selectedBrand)) selectedBrand = '';
  });
  let search = $state('');
  const sortOptions = [
    { value: 'newest', label: 'Recently added' },
    { value: 'oldest', label: 'First added' },
    { value: 'priority', label: 'Priority' },
    { value: 'title-asc', label: 'Title: A–Z' },
    { value: 'title-desc', label: 'Title: Z–A' }
  ] as const;
  let sort = $state<(typeof sortOptions)[number]['value']>('newest');
  const titleCollator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

  function compareEntries(a: Fragrance, b: Fragrance) {
    const addedOrder = (a.createdAt ?? '').localeCompare(b.createdAt ?? '') || (a.id ?? 0) - (b.id ?? 0);
    if (sort === 'newest') return -addedOrder;
    if (sort === 'oldest') return addedOrder;
    if (sort === 'priority') return b.priority - a.priority || -addedOrder;
    const titleOrder = titleCollator.compare(a.name, b.name);
    return (sort === 'title-asc' ? titleOrder : -titleOrder) || addedOrder;
  }
  const filters = [
    { name: 'All', icon: 'grid', shelf: null },
    { name: 'Owned', icon: 'library', shelf: 'Collection' },
    { name: 'Wishlist', icon: 'wishlist', shelf: 'Wishlist' },
    { name: 'Empties', icon: 'empties', shelf: 'Empties' }
  ] as const;
  let layout = $state<'grid' | 'list'>('grid');
  let page = $state(1);
  let openMenuId = $state<number | null>(null);
  let menuTrigger: HTMLButtonElement | undefined;
  let fileInput = $state<HTMLInputElement>();
  let listElement = $state<HTMLDivElement>();
  const categories = [
    { value: 'Women', icon: '/female.svg' },
    { value: 'Men', icon: '/male.svg' },
    { value: 'Unisex', icon: '/unisex-symbol-color-icon.svg' }
  ];
  const sexIconFor = (audience: string) => categories.find((item) => item.value === audience)?.icon ?? categories[2].icon;
  const visibleEntries = $derived(brandEntries.filter((item) =>
    (brandsMode || activeShelf === 'Collection' ? (filterShelf === null || item.shelf === filterShelf) : item.shelf === activeShelf) &&
    `${item.name} ${item.brand} ${item.collection}`.toLowerCase().includes(search.toLowerCase())
  ).sort(compareEntries));
  const isNewCollection = $derived(!collectionLoading && !collectionError && !brandsMode && entries.length === 0 && activeShelf === 'Collection' && !search);
  const pageCount = $derived(Math.max(1, Math.ceil(visibleEntries.length / pageSize)));
  const currentPage = $derived(Math.min(page, pageCount));
  const pagedEntries = $derived(visibleEntries.slice((currentPage - 1) * pageSize, currentPage * pageSize));
  const paginationItems = $derived.by(() => {
    if (pageCount <= 5) return Array.from({ length: pageCount }, (_, index) => index + 1);
    if (currentPage <= 2) return [1, 2, 3, 'after', pageCount] as const;
    if (currentPage >= pageCount - 1) return [1, 'before', pageCount - 2, pageCount - 1, pageCount] as const;
    return [
      1,
      ...(currentPage > 3 ? ['before'] : []),
      currentPage - 1,
      currentPage,
      currentPage + 1,
      ...(currentPage < pageCount - 2 ? ['after'] : []),
      pageCount
    ];
  });

  $effect(() => {
    search;
    activeShelf;
    brandsMode;
    selectedBrand;
    filterShelf;
    sort;
    layout;
    openMenuId = null;
  });

  $effect(() => {
    search;
    activeShelf;
    brandsMode;
    selectedBrand;
    filterShelf;
    sort;
    pageSize;
    page = 1;
  });

  async function changePage(nextPage: number) {
    page = nextPage;
    openMenuId = null;
    await tick();
    listElement?.scrollIntoView({
      behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth',
      block: 'start'
    });
  }

  function dismissMenu(event: KeyboardEvent) {
    if (event.key !== 'Escape' || openMenuId === null || !menuTrigger?.parentElement?.contains(document.activeElement)) return;
    event.preventDefault();
    openMenuId = null;
    menuTrigger.focus();
  }

  function dismissMenuOutside(event: PointerEvent) {
    if (openMenuId === null || !(event.target instanceof Node)) return;
    if (!menuTrigger?.parentElement?.contains(event.target)) openMenuId = null;
  }
</script>

<svelte:window onkeydown={dismissMenu} onpointerdown={dismissMenuOutside} />

<div class="page-content collection-page">
  <div class="heading collection-heading">
    <div>
      <h1>{brandsMode ? 'Brands' : activeShelf}</h1>
      <p>{brandsMode ? 'Explore fragrances from the brands you’ve added.' : activeShelf === 'Wishlist' ? 'Fragrances you want to try.' : activeShelf === 'Empties' ? 'Fragrances you’ve finished.' : 'Your personal fragrance catalogue.'}</p>
    </div>
    {#if !isNewCollection}
      <button class="primary-button" onclick={onAdd}><NavIcon name="add" size={18} />Add fragrance</button>
    {/if}
  </div>
  {#if success}<div class="message success" role="status">{success}</div>{/if}
  {#if error}<div class="message error" role="alert">{error}</div>{/if}
  {#if webdavBackup?.needsSync}<div class="message import-result" role="status">This WebDAV folder already has backups. Sync them before making changes on this device.</div>{/if}
  {#if csvReport?.kind === 'fragrances'}
    <div class="message import-result" role="status"><strong>Imported {csvReport.result.imported} {csvReport.result.imported === 1 ? 'fragrance' : 'fragrances'}.</strong>{#if csvReport.result.duplicates.length}<p>Skipped {csvReport.result.duplicates.length} duplicate {csvReport.result.duplicates.length === 1 ? 'fragrance' : 'fragrances'}:</p><ul>{#each csvReport.result.duplicates as duplicate}<li>{duplicate}</li>{/each}</ul>{/if}</div>
  {/if}
  {#if collectionLoading}
    <div class="empty-state" role="status">Loading fragrances…</div>
  {:else if collectionError}
    <section class="empty-state">
      <h2>Could not load fragrances</h2>
      <p role="alert">{collectionError}</p>
      <button class="back-button" onclick={onRetry}><NavIcon name="refresh" size={18} />Retry</button>
    </section>
  {:else}
    {#if brandsMode}
      <div class="brand-selector">
        <span>Brand</span>
        <SelectMenu label="Filter by brand" bind:value={selectedBrand} options={[
          { value: '', label: `All brands (${brands.length})` },
          ...brands.map((brand) => ({ value: brand.key, label: `${brand.name} (${brand.count})` }))
        ]} />
      </div>
    {/if}
    <div class="collection-toolbar">
      <div class="collection-controls">
        <label class="search-box"><NavIcon name="search" size={18} /><input type="search" aria-label="Search fragrances" placeholder="Search fragrances or brands" bind:value={search} /></label>
        <div class="csv-actions">
          {#if webdavBackup}<button class="back-button collection-sync" type="button" disabled={webdavSyncing} onclick={onSync}><NavIcon name="refresh" size={18} /><span>{webdavSyncing ? 'Syncing…' : 'Sync from WebDAV'}</span></button>{/if}
          <button class="back-button" disabled={csvBusy} onclick={() => fileInput?.click()}><NavIcon name="import" size={18} /><span>Import CSV</span></button>
          <button class="back-button" disabled={csvBusy} onclick={onExport}><NavIcon name="export" size={18} /><span>Export CSV</span></button>
          <input type="file" accept=".csv,.xlsx,.xls,text/csv" bind:this={fileInput} onchange={onImport} hidden />
        </div>
      </div>
      <div class="collection-subbar">
        {#if brandsMode || activeShelf === 'Collection'}
          <div class="shelf-filters" role="group" aria-label="Filter fragrances">
            {#each filters as option (option.name)}
              <button type="button" class:active={filterShelf === option.shelf} aria-pressed={filterShelf === option.shelf} onclick={() => filterShelf = option.shelf}>
                <NavIcon name={option.icon} size={16} /><span>{option.name}</span>
                <span class="filter-count">{option.shelf === null ? brandEntries.length : brandEntries.filter((item) => item.shelf === option.shelf).length}</span>
              </button>
            {/each}
          </div>
        {/if}
        <div class="collection-view">
          <div class="collection-sort">
            <span class="sort-label">Sort by</span>
            <SelectMenu label="Sort fragrances" bind:value={sort} options={[...sortOptions]} />
          </div>
          <span class="collection-result-count" role="status">{visibleEntries.length} {visibleEntries.length === 1 ? 'fragrance' : 'fragrances'}</span>
          <div class="layout-switch" role="group" aria-label="Collection layout">
            <button type="button" class:active={layout === 'grid'} aria-label="Grid view" aria-pressed={layout === 'grid'} onclick={() => layout = 'grid'}><NavIcon name="grid" size={18} /></button>
            <button type="button" class:active={layout === 'list'} aria-label="List view" aria-pressed={layout === 'list'} onclick={() => layout = 'list'}><NavIcon name="list" size={18} /></button>
          </div>
        </div>
      </div>
    </div>
    {#if visibleEntries.length === 0}
      <section class="empty-state" class:collection-welcome={isNewCollection} aria-labelledby="empty-collection-title">
        <div class="empty-copy">
          <h2 id="empty-collection-title">{isNewCollection ? 'Your collection is waiting' : 'No fragrances found'}</h2>
          <p>{isNewCollection ? 'Add your first fragrance to start your scent journal.' : search || selectedBrand || (brandsMode && filterShelf) ? 'Try another search or filter.' : brandsMode ? 'Add a fragrance with a brand to see it here.' : 'Fragrances on this shelf will appear here.'}</p>
          {#if isNewCollection}<button class="primary-button" onclick={onAdd}>Add your first fragrance <NavIcon name="forward" size={18} /></button>{/if}
        </div>
        {#if isNewCollection}
          <div class="empty-art" aria-hidden="true"><span><NavIcon name="bottle" size={68} /></span></div>
        {/if}
      </section>
    {:else}
      <div class="fragrance-grid" class:list-layout={layout === 'list'} bind:this={listElement}>
        {#each pagedEntries as item (item.id ?? item)}
          <article class="fragrance-card" data-copy-fragrance={onCopyImage && item.imageUrl ? item.id : undefined}>
            <div class="fragrance-info">
              <h2><button class="fragrance-open" type="button" onclick={() => { openMenuId = null; onOpen(item); }}>{item.name}</button></h2>
              {#if item.brand || item.year}
                <div class="fragrance-byline">
                  {#if item.brand}<span>{item.brand}</span>{/if}
                  {#if item.brand && item.year}<span aria-hidden="true">·</span>{/if}
                  {#if item.year}<span class="fragrance-year">{item.year}</span>{/if}
                </div>
              {/if}
              {#if item.id !== undefined}
                <div class="card-priority"><FragrancePriority fragrance={item} onChange={onChangePriority} /></div>
              {/if}
            </div>
            <div class="fragrance-art" aria-hidden="true">
              {#if item.imageUrl}<AsyncImage src={item.imageUrl} />{:else}<NavIcon name="bottle" size={60} />{/if}
            </div>
            <div class="fragrance-footer">
              <div class="listing-meta">
                <img class="sex-icon" src={sexIconFor(item.audience)} alt={item.audience} title={item.audience} />
                <span class="concentration-label">{item.concentration || 'Concentration not set'}</span>
              </div>
              <div class="card-menu-wrap" onfocusout={(event) => { if (!event.currentTarget.contains(event.relatedTarget as Node | null)) openMenuId = null; }}>
                <button class="card-menu" type="button" aria-label={`Actions for ${item.name}`} aria-expanded={openMenuId === item.id} onclick={(event) => {
                  menuTrigger = event.currentTarget;
                  openMenuId = openMenuId === item.id ? null : (item.id ?? null);
                }}><NavIcon name="more" size={18} /></button>
                {#if openMenuId === item.id}
                  <div class="card-dropdown" role="group" aria-label={`Actions for ${item.name}`}>
                    <button type="button" onclick={() => { openMenuId = null; onEdit(item); }}><NavIcon name="edit" size={16} /> Edit</button>
                    {#if onCopyImage && item.imageUrl && item.id !== undefined}
                      {@const id = item.id}
                      <button type="button" onclick={() => { openMenuId = null; menuTrigger?.focus(); onCopyImage(id); }}>Copy image</button>
                    {/if}
                    <button type="button" disabled={pictureSaving} onclick={() => changePicture(item)}><NavIcon name="bottle" size={16} /> Change picture</button>
                    <button type="button" class="delete-action" onclick={() => { openMenuId = null; onDelete(item); }}><NavIcon name="trash" size={16} /> Delete</button>
                  </div>
                {/if}
              </div>
            </div>
            {#if pictureId === item.id}
              <form class="picture-editor" aria-label={`Change picture for ${item.name}`} onsubmit={(event) => { event.preventDefault(); void savePicture(item); }}>
                <label for={`picture-${item.id}`}>Picture URL</label>
                <input class="text-input" id={`picture-${item.id}`} type="url" bind:this={pictureInput} bind:value={pictureUrl} disabled={pictureSaving} placeholder="https://example.com/bottle.jpg" aria-describedby={`picture-hint-${item.id}`} />
                <small id={`picture-hint-${item.id}`}>Paste an image link, or leave blank to remove the picture.</small>
                {#if /^https?:\/\//i.test(pictureUrl.trim())}<img class="picture-preview" src={pictureUrl.trim()} alt={`New picture for ${item.name}`} />{/if}
                {#if pictureError}<p class="message error" role="alert">{pictureError}</p>{/if}
                <div class="picture-actions">
                  <button class="back-button" type="button" disabled={pictureSaving} onclick={closePicture}>Cancel</button>
                  <button class="primary-button" type="submit" disabled={pictureSaving || pictureUrl.trim() === item.imageUrl}>{pictureSaving ? 'Saving…' : 'Save picture'}</button>
                </div>
              </form>
            {/if}
          </article>
        {/each}
      </div>
      <nav class="pagination" aria-label="Fragrance pagination">
        <span class="pagination-summary" aria-live="polite" aria-atomic="true">
          <strong>{(currentPage - 1) * pageSize + 1}–{Math.min(currentPage * pageSize, visibleEntries.length)} of {visibleEntries.length}</strong>
          Fragrances
        </span>
        <label class="page-limit">Per page
          <select bind:value={pageSize}>
            {#each [6, 12, 24, 48] as size}<option value={size}>{size}</option>{/each}
          </select>
        </label>
        {#if pageCount > 1}
          <div class="pagination-controls">
            <button class="pagination-step" type="button" aria-label="Previous page" disabled={currentPage === 1} onclick={() => changePage(currentPage - 1)}>
              <NavIcon name="chevron-left" size={14} /> Prev
            </button>
            <div class="pagination-pages">
              {#each paginationItems as item (item)}
                {#if typeof item === 'number'}
                  <button type="button" aria-label={`Page ${item}`} aria-current={item === currentPage ? 'page' : undefined} onclick={() => changePage(item)}>{item}</button>
                {:else}
                  <span aria-hidden="true">…</span>
                {/if}
              {/each}
            </div>
            <button class="pagination-step" type="button" disabled={currentPage === pageCount} onclick={() => changePage(currentPage + 1)}>
              Next <NavIcon name="chevron-right" size={14} />
            </button>
          </div>
        {/if}
      </nav>
    {/if}
  {/if}
</div>

<style>
  .collection-toolbar .collection-sync:disabled { opacity: .48; filter: grayscale(1); cursor: wait; }
  .card-priority { display: flex; margin-top: var(--space-2xs); }
  .fragrance-grid:not(.list-layout) .card-priority { justify-content: center; }
  .collection-toolbar {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-xs);
    margin-bottom: var(--space-lg);
    padding: var(--space-sm);
    border: 1px solid var(--glass-line);
    border-radius: var(--radius-card);
    background: var(--glass-hero), var(--glass-panel);
    box-shadow: var(--glass-polish);
  }
  .collection-toolbar .collection-controls {
    display: grid;
    grid-template-columns: minmax(200px, 2.1fr) minmax(max-content, 3fr);
    gap: var(--space-xs);
    margin: 0;
  }
  .collection-toolbar .search-box {
    width: 100%;
    max-width: none;
    min-width: 0;
    border-color: var(--glass-line);
    border-radius: var(--radius-input);
    background: color-mix(in oklab, var(--glass-panel) 64%, transparent);
  }
  .collection-toolbar .search-box input { font-size: var(--text-sm); }
  .collection-toolbar .csv-actions {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(max-content, 1fr);
    gap: var(--space-xs);
  }
  .collection-toolbar .csv-actions button {
    justify-content: flex-start;
    min-height: 44px;
    padding-inline: var(--space-sm);
    border-radius: var(--radius-input);
    white-space: nowrap;
  }
  .collection-toolbar .collection-subbar {
    flex-direction: row;
    align-items: center;
    gap: var(--space-xs) var(--space-md);
    margin: 0;
    padding: var(--space-xs);
    border-radius: var(--radius-menu);
    background: color-mix(in oklab, var(--glass-panel) 76%, transparent);
    box-shadow: none;
  }
  .collection-toolbar .shelf-filters {
    display: flex;
    flex-wrap: wrap;
    overflow: visible;
  }
  .collection-toolbar .shelf-filters button {
    gap: var(--space-2xs);
    padding-inline: var(--space-xs);
    border-radius: var(--radius-input);
  }
  .collection-toolbar .shelf-filters button.active .filter-count { color: inherit; }
  .collection-toolbar .collection-view {
    flex: 1 1 auto;
    justify-content: space-between;
    gap: var(--space-xs);
    min-width: 0;
  }
  .collection-toolbar .shelf-filters + .collection-view {
    border-inline-start: 1px solid var(--glass-line);
    padding-inline-start: var(--space-sm);
  }
  .collection-sort { min-width: 0; }
  .collection-sort :global(.select-trigger) {
    min-width: min(180px, 100%);
    border-color: var(--glass-line);
  }
  .collection-toolbar .layout-switch {
    flex-shrink: 0;
    padding: 3px;
    border-radius: var(--radius-input);
    background: var(--color-paper-3);
  }
  .collection-toolbar .layout-switch button {
    min-width: 48px;
    border-radius: calc(var(--radius-input) - 3px);
  }
  .collection-result-count {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  @media (max-width: 680px) {
    .collection-toolbar .collection-controls { grid-template-columns: minmax(0, 1fr); }
    .collection-toolbar .csv-actions {
      grid-auto-flow: row;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      width: 100%;
    }
    .collection-toolbar .csv-actions button { justify-content: center; }
    .collection-toolbar .collection-sync { grid-column: 1 / -1; }
    .collection-toolbar .collection-view { flex-basis: 100%; flex-wrap: nowrap; }
    .collection-sort { flex: 1; }
    .collection-sort :global(.select-trigger) { width: 100%; min-width: 0; }
    .collection-toolbar .shelf-filters + .collection-view {
      border-inline-start: 0;
      padding-inline-start: 0;
    }
  }
  @media (max-width: 360px) {
    .collection-toolbar .csv-actions button { gap: var(--space-2xs); padding-inline: var(--space-2xs); font-size: var(--text-xs); }
    .collection-toolbar .layout-switch button { min-width: 40px; }
  }

  .pagination {
    flex-wrap: wrap;
    gap: var(--space-sm) var(--space-md);
    padding: 12px 18px;
    border: 5px solid transparent;
    border-radius: 18px;
    background: var(--glass-stage) padding-box, var(--glass-arc) border-box;
    box-shadow: var(--glass-polish);
    color: var(--color-ink-2);
  }
  .page-limit { display: inline-flex; align-items: center; gap: 6px; }
  .page-limit select { min-height: 40px; padding-inline: 8px; }
  .pagination-summary { display: grid; gap: 2px; }
  .pagination-summary strong { color: var(--color-ink); font-size: 0.875rem; }
  .pagination > .pagination-controls, .pagination-pages {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
  }
  .pagination > .pagination-controls { gap: 8px; }
  .pagination-pages span { padding-inline: 5px; }
  .pagination button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 34px;
    padding-inline: 7px;
    border-radius: 11px;
    color: var(--color-ink-2);
  }
  .pagination .pagination-step {
    padding-inline: 10px;
    color: var(--color-ink);
    font-weight: 650;
  }
  .pagination .pagination-step:last-child { padding-inline: 16px; }
  .pagination button[aria-current='page'],
  .pagination button[aria-current='page']:hover {
    border-color: var(--color-accent);
    background: var(--color-accent);
    color: var(--color-accent-ink);
    font-weight: 700;
  }
  .pagination button:focus-visible { outline: 2px solid var(--color-focus); outline-offset: 2px; }
  @media (max-width: 420px) {
    .pagination { padding: 10px; }
    .pagination > .pagination-controls { justify-content: flex-start; gap: 5px; }
    .pagination .pagination-step, .pagination .pagination-step:last-child { padding-inline: 7px; }
  }

  .brand-selector { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-sm); margin-bottom: var(--space-md); color: var(--color-ink); }

  /* Keep controls above the fragrance title's full-card click target. */
  .picture-editor { position: relative; z-index: 2; grid-column: 1 / -1; display: grid; gap: var(--space-sm); min-width: 0; padding: var(--space-md); border-top: 1px solid var(--color-rule); }
  .picture-editor small { line-height: 1.5; }
  .picture-preview { width: 100%; height: 120px; object-fit: contain; }
  .picture-actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--space-sm); }
</style>
