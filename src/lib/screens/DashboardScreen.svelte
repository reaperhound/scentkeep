<script lang="ts">
  import ListingSortMenu from '$lib/ListingSortMenu.svelte';
  import { compareByDate, type ListingSort } from '$lib/date-sort';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import type { Fragrance, FragranceAccordIndex, NoteImage } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';
  let { entries, noteImages, noteLibraryLoading, noteLibraryError, accordIndex, accordIndexLoading, accordIndexError,
    loading, collectionError, error, onRetry, onRetryNotes, onRetryAccords, onAdd, onShelf, onOpen, onOpenNote, onBrands, onNotes, onSettings }: {
    entries: Fragrance[]; noteImages: NoteImage[]; loading: boolean; collectionError: string; error: string;
    noteLibraryLoading: boolean; noteLibraryError: string;
    accordIndex: FragranceAccordIndex; accordIndexLoading: boolean; accordIndexError: string;
    onRetry: () => void; onAdd: () => void;
    onRetryNotes: () => void; onRetryAccords: () => void;
    onShelf: (shelf: Fragrance['shelf'], filter?: Fragrance['shelf']) => void; onOpen: (item: Fragrance) => void;
    onOpenNote: (note: string) => void;
    onBrands: () => void; onNotes: () => void; onSettings: () => void;
  } = $props();
  const shelves = [
    { shelf: 'Collection', label: 'Owned', icon: 'collection' },
    { shelf: 'Wishlist', label: 'Wishlist', icon: 'wishlist' },
    { shelf: 'Empties', label: 'Empties', icon: 'empties' }
  ] as const;
  const counts = $derived(entries.reduce((totals, item) => {
    totals[item.shelf]++;
    return totals;
  }, { Collection: 0, Wishlist: 0, Empties: 0 }));
  const owned = $derived(entries.filter((item) => item.shelf === 'Collection'));
  let expandedAccord = $state('');
  let showAllAccords = $state(false);
  let accordFragranceSort = $state<ListingSort>('default');
  let noteSort = $state<ListingSort>('default');
  let fragranceSort = $state<ListingSort>('last-created');
  const accordRanking = $derived.by(() => {
    const groups = new Map<string, { key: string; label: string; fragrances: Fragrance[] }>();
    for (const item of owned) {
      if (item.id === undefined) continue;
      for (const { key, label } of accordIndex[item.id] ?? []) {
        const group = groups.get(key);
        if (group) group.fragrances.push(item);
        else groups.set(key, { key, label, fragrances: [item] });
      }
    }
    return [...groups.values()].sort((a, b) => b.fragrances.length - a.fragrances.length || a.label.localeCompare(b.label));
  });

  function noteKeys(item: Fragrance) {
    return new Set([...item.topNotes, ...item.heartNotes, ...item.baseNotes].map(noteKey).filter(Boolean));
  }

  function noteKey(name: string) {
    return name.trim().toLowerCase();
  }

  const ownedNotes = $derived(new Set(owned.flatMap((item) => [...noteKeys(item)])));
  const suggestedNotes = $derived.by(() => {
    const wishlistNotes = new Map<string, number>();
    for (const item of entries) {
      if (item.shelf !== 'Wishlist') continue;
      for (const key of noteKeys(item)) wishlistNotes.set(key, (wishlistNotes.get(key) ?? 0) + 1);
    }
    return noteImages.filter(({ name }) => !ownedNotes.has(noteKey(name)))
      .map((note) => ({ ...note, wishlistCount: wishlistNotes.get(noteKey(note.name)) ?? 0 }))
      .sort((a, b) => compareByDate(a, b, noteSort) || b.wishlistCount - a.wishlistCount || b.usageCount - a.usageCount || a.name.localeCompare(b.name))
      .slice(0, 6);
  });
  const recent = $derived([...entries].sort((a, b) => compareByDate(a, b, fragranceSort)).slice(0, 5));
  const brands = $derived.by(() => {
    const groups = new Map<string, { name: string; count: number }>();
    for (const item of entries) {
      const name = item.brand.trim();
      if (!name) continue;
      const key = name.toLocaleLowerCase();
      const group = groups.get(key);
      if (group) group.count++; else groups.set(key, { name, count: 1 });
    }
    return [...groups.values()].sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
  });
</script>

<div class="page-content dashboard">
  <div class="dashboard-hero">
    <div class="shelf-light" aria-hidden="true"></div>
    <div class="heading">
      <div><h1>Your fragrance journal</h1><p>See what you own, want to try, and have finished.</p></div>
      <button class="primary-button" onclick={onAdd}><NavIcon name="add" size={18} />Add fragrance</button>
    </div>
    {#if loading}
      <div class="dashboard-loading" role="status">Loading your fragrance journal…</div>
    {:else if collectionError}
      <div class="dashboard-recovery">
        <p class="message error" role="alert">{collectionError}</p>
        <button class="back-button" onclick={onRetry}><NavIcon name="refresh" size={18} />Retry loading fragrances</button>
      </div>
    {:else}
      <nav class="shelf-overview" aria-label="Your fragrance shelves">
        {#each shelves as shelf}
          <button class="shelf-lens" onclick={() => onShelf(shelf.shelf, shelf.shelf === 'Collection' ? shelf.shelf : undefined)}>
            <span class="shelf-icon"><NavIcon name={shelf.icon} size={23} /></span>
            <span class="shelf-summary"><span>{shelf.label}</span><strong>{counts[shelf.shelf]}</strong></span>
            <span class="shelf-arrow"><NavIcon name="forward" size={16} /></span>
          </button>
        {/each}
      </nav>
    {/if}
  </div>
  {#if error}<div class="message error" role="alert">{error}</div>{/if}
  {#if !loading && !collectionError}
    <div class="dashboard-columns">
      <section class="dashboard-pane glass-panel" aria-labelledby="owned-accords-title">
        <div class="section-heading"><h2 id="owned-accords-title">Most owned accords</h2></div>
        {#if !owned.length}
          <p class="section-description">Add a fragrance to your Collection to see its accords here.</p>
        {:else if accordIndexLoading}
          <p class="section-description" role="status">Counting accords in your collection…</p>
        {:else if accordIndexError}
          <p class="section-description" role="alert">Could not load accords. {accordIndexError}</p>
          <button class="section-link" type="button" onclick={onRetryAccords}>Retry accords</button>
        {:else if !accordRanking.length}
          <p class="section-description">Add categories to your perfume notes to see which accords you own.</p>
        {:else}
          <p class="section-description">Counts are out of {owned.length} owned {owned.length === 1 ? 'fragrance' : 'fragrances'}. A fragrance can have several accords.</p>
          <ul class="accord-ranking">
            {#each (showAllAccords ? accordRanking : accordRanking.slice(0, 6)) as { key, label, fragrances } (key)}
              <li>
                <button class="accord-row" type="button" aria-expanded={expandedAccord === key} onclick={() => expandedAccord = expandedAccord === key ? '' : key}>
                  <span>{label}</span>
                  <strong>{fragrances.length}</strong>
                  <NavIcon name="chevron-right" size={16} />
                  <span class="accord-track" aria-hidden="true"><span style:width={`${fragrances.length / owned.length * 100}%`}></span></span>
                </button>
                {#if expandedAccord === key}
                  <div class="accord-fragrance-sort">
                    <ListingSortMenu label="Sort fragrances with this accord" bind:value={accordFragranceSort} defaultLabel="Default order" />
                  </div>
                  <ul class="accord-fragrances" aria-label={`Owned fragrances with ${label}`}>
                    {#each [...fragrances].sort((a, b) => compareByDate(a, b, accordFragranceSort)) as item (item.id ?? item)}
                      <li><button type="button" onclick={() => onOpen(item)}>{item.name}{#if item.brand}<small>{item.brand}</small>{/if}</button></li>
                    {/each}
                  </ul>
                {/if}
              </li>
            {/each}
          </ul>
          {#if accordRanking.length > 6}
            <button class="section-link" type="button" aria-expanded={showAllAccords} onclick={() => showAllAccords = !showAllAccords}>{showAllAccords ? 'Show top accords' : `Show all ${accordRanking.length} accords`}</button>
          {/if}
        {/if}
      </section>
      <section class="dashboard-pane glass-panel" aria-labelledby="suggested-notes-title">
        <div class="section-heading"><h2 id="suggested-notes-title">Notes to explore</h2></div>
        {#if noteLibraryLoading}
          <p class="section-description" role="status">Loading note suggestions…</p>
        {:else if noteLibraryError}
          <p class="section-description" role="alert">Could not load the note library. {noteLibraryError}</p>
          <button class="section-link" type="button" onclick={onRetryNotes}>Retry notes</button>
        {:else if !ownedNotes.size}
          <p class="section-description">Add notes to an owned fragrance to see what’s missing from your collection.</p>
        {:else if !suggestedNotes.length}
          <p class="section-description">Every note in your library appears in at least one owned fragrance.</p>
        {:else}
          <p class="section-description">Missing from your recorded Collection notes.</p>
          <ListingSortMenu label="Sort notes to explore" bind:value={noteSort} defaultLabel="Wishlist notes first" />
          <ul class="note-suggestions-list">
            {#each suggestedNotes as note (note.name)}
              <li>
                <button type="button" class="suggested-note" id={`dashboard-note-${encodeURIComponent(note.name)}`} onclick={() => onOpenNote(note.name)}>
                  <span><strong>{note.name}</strong>{#if note.categories.length}<small>{note.categories.slice(0, 2).join(', ')}</small>{/if}</span>
                  {#if note.wishlistCount}<span class="wishlist-count">{note.wishlistCount} on Wishlist</span>{/if}
                  <NavIcon name="forward" size={16} />
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    </div>
    <div class="dashboard-columns">
      <section class="dashboard-pane glass-panel" aria-labelledby="recent-title">
        <div class="section-heading">
          <h2 id="recent-title">{fragranceSort === 'last-created' ? 'Recently added' : 'Fragrances'}</h2>
          <button class="section-link" onclick={() => onShelf('Collection')}>View collection <NavIcon name="forward" size={16} /></button>
        </div>
        {#if recent.length}
          <ListingSortMenu label="Sort dashboard fragrances" bind:value={fragranceSort} />
          <div class="recent-list">
            {#each recent as item (item.id ?? item)}
              <button class="recent-fragrance" onclick={() => onOpen(item)}>
                <span class="bottle-art">{#if item.imageUrl}<AsyncImage src={item.imageUrl} />{:else}<NavIcon name="bottle" size={26} />{/if}</span>
                <span class="fragrance-copy"><strong>{item.name}</strong>{#if item.brand}<span>{item.brand}</span>{/if}</span>
                <span class="shelf-name">{item.shelf === 'Collection' ? 'Owned' : item.shelf}</span><NavIcon name="forward" size={16} />
              </button>
            {/each}
          </div>
        {:else}
          <div class="dashboard-empty">
            <span class="bottle-art"><NavIcon name="bottle" size={32} /></span>
            <div><h3>Start your scent journal</h3><p>Add your first fragrance to see it here.</p><button class="back-button" onclick={onAdd}>Add your first fragrance <NavIcon name="forward" size={16} /></button></div>
          </div>
        {/if}
      </section>
      <section class="dashboard-pane glass-panel" aria-labelledby="brands-title">
        <div class="section-heading">
          <h2 id="brands-title">Your brands</h2>
          <button class="section-link" onclick={onBrands}>{brands.length ? `Browse ${brands.length}` : 'Browse brands'} <NavIcon name="forward" size={16} /></button>
        </div>
        {#if brands.length}
          <ol class="brand-ranking">
            {#each brands.slice(0, 5) as brand}
              <li><span>{brand.name}</span><strong>{brand.count} <span>{brand.count === 1 ? 'fragrance' : 'fragrances'}</span></strong></li>
            {/each}
          </ol>
        {:else}<p class="section-description">Your brands will appear when you add a fragrance.</p>{/if}
      </section>
    </div>
  {/if}
  <div class="journal-links glass-panel">
    <button onclick={onNotes}><NavIcon name="notes" size={20} /><span>Perfume notes<small>{noteImages.length} {noteImages.length === 1 ? 'note' : 'notes'} in your library</small></span><NavIcon name="forward" size={16} /></button>
    <button onclick={onSettings}><NavIcon name="settings" size={20} /><span>Settings &amp; backups<small>Manage connections and saved data</small></span><NavIcon name="forward" size={16} /></button>
  </div>
</div>

<style>
  .dashboard-hero {
    position: relative;
    display: grid;
    gap: clamp(24px, 3vw, 40px);
    padding: clamp(24px, 3vw, 40px);
    overflow: clip;
    border: 1px solid var(--glass-line);
    border-radius: var(--radius-hero);
    background: var(--glass-hero);
    box-shadow: var(--glass-lift);
  }

  .shelf-light {
    position: absolute;
    inset: 0;
    pointer-events: none;
    overflow: clip;
  }

  .shelf-light::before, .shelf-light::after {
    position: absolute;
    width: min(78%, 760px);
    height: 132%;
    border-radius: 50%;
    content: '';
  }

  .shelf-light::before {
    top: -58%;
    right: -7%;
    transform: rotate(-24deg);
    background: radial-gradient(ellipse at 59% 68%, transparent 35%, var(--glass-prism-1) 78%), var(--glass-arc);
    box-shadow: inset 0 -2px 4px var(--glass-rim), inset 0 -18px 32px -22px var(--glass-rim), 0 19px 34px -18px var(--glass-prism-shadow);
    opacity: .65;
  }

  .shelf-light::after {
    bottom: -99%;
    right: -14%;
    transform: rotate(-16deg);
    background: var(--glass-arc);
    box-shadow: inset 1px 2px 8px var(--glass-rim), inset 0 20px 48px var(--glass-prism-2), 0 -14px 44px -16px var(--glass-prism-shadow);
  }

  .dashboard .heading, .shelf-overview, .dashboard-loading, .dashboard-recovery { position: relative; }
  .dashboard .heading { align-items: end; margin: 0; }
  .dashboard .heading h1 { max-width: 18ch; font-size: 3.25rem; }
  .dashboard .heading p { color: var(--color-ink-2); }
  .dashboard .message { margin-top: var(--space-md); }
  .shelf-overview { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--space-sm); }

  .shelf-lens {
    display: flex;
    align-items: center;
    gap: clamp(8px, 1.3vw, 18px);
    min-width: 0;
    min-height: 108px;
    padding: var(--space-md);
    color: var(--color-ink);
    text-align: start;
    border-radius: var(--radius-card);
  }

  .shelf-icon, .bottle-art {
    position: relative;
    display: grid;
    flex: none;
    place-items: center;
    width: 46px;
    aspect-ratio: 1;
    border-radius: var(--radius-input);
    background: var(--glass-stage);
    color: var(--color-accent);
    box-shadow: var(--glass-polish);
    overflow: clip;
  }
  .shelf-summary { display: grid; gap: 2px; font-weight: 600; font-size: var(--text-sm); }
  .shelf-summary strong { font: 700 1.875rem/1.15 var(--font-display); font-variant-numeric: tabular-nums; }
  .shelf-arrow { margin-inline-start: auto; color: var(--color-muted); }

  .dashboard-columns { display: grid; grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr); gap: var(--space-md); margin: var(--space-lg) 0 var(--space-md); }
  .dashboard-pane { min-width: 0; padding: var(--space-lg); }
  .section-heading { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: var(--space-xs); margin-bottom: var(--space-md); }
  .section-heading h2 { font-size: var(--text-lg); line-height: 1.25; }
  .section-link { display: inline-flex; align-items: center; gap: 4px; padding: 0; min-height: 44px; border: 0; background: transparent; color: var(--color-accent); font-weight: 650; font-size: var(--text-xs); }
  .section-link:hover { text-decoration: underline; }
  .section-description, .dashboard-loading, .dashboard-empty p { color: var(--color-muted); font-size: var(--text-sm); }
  .dashboard-loading { display: flex; align-items: center; min-height: 108px; }
  .dashboard-recovery .message { margin: 0 0 var(--space-sm); }

  .recent-fragrance { display: flex; align-items: center; gap: var(--space-sm); width: 100%; padding: var(--space-xs); border: 0; border-radius: var(--radius-input); background: transparent; text-align: start; }
  .recent-fragrance + .recent-fragrance { margin-top: var(--space-3xs); }
  .recent-fragrance:hover, .journal-links button:hover { background: var(--glass-hover); }
  .fragrance-copy { display: grid; gap: 2px; flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .fragrance-copy > span, .shelf-name, small { font-size: var(--text-xs); color: var(--color-muted); }
  .shelf-name { flex-shrink: 0; padding: 3px 9px; border-radius: var(--radius-pill); background: var(--glass-hover); }

  .brand-ranking { list-style: none; padding: 0; margin: 0; }
  .brand-ranking li { display: flex; justify-content: space-between; align-items: baseline; gap: var(--space-sm); padding: var(--space-sm) 0; overflow-wrap: anywhere; }
  .brand-ranking li + li { border-top: 1px solid var(--color-rule); }
  .brand-ranking strong { white-space: nowrap; font-variant-numeric: tabular-nums; }
  .brand-ranking strong span { font-size: var(--text-xs); font-weight: normal; color: var(--color-muted); }

  .accord-ranking, .accord-fragrances, .note-suggestions-list { list-style: none; padding: 0; margin: 0; }
  .accord-ranking, .note-suggestions-list { margin-top: var(--space-sm); }
  .accord-row, .suggested-note {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-2xs) var(--space-sm);
    width: 100%;
    min-height: 44px;
    padding: var(--space-xs);
    border: 0;
    border-radius: var(--radius-input);
    background: transparent;
    text-align: start;
    overflow-wrap: anywhere;
  }
  .accord-row:hover, .accord-row[aria-expanded='true'], .suggested-note:hover { background: var(--glass-hover); }
  .accord-row > strong, .wishlist-count { font-variant-numeric: tabular-nums; }
  .accord-row > :global(svg), .suggested-note > :global(svg) { grid-column: 3; color: var(--color-muted); }
  .accord-row[aria-expanded='true'] > :global(svg) { transform: rotate(90deg); }
  .accord-track { grid-column: 1 / -1; height: 4px; overflow: clip; border-radius: var(--radius-pill); background: var(--color-rule); }
  .accord-track > span { display: block; height: 100%; border-radius: inherit; background: var(--color-accent); }
  .accord-fragrance-sort { margin: var(--space-xs); }
  .accord-fragrances { max-height: 14rem; margin-inline: var(--space-xs); padding-inline-start: var(--space-sm); overflow-y: auto; border-inline-start: 1px solid var(--color-rule); }
  .accord-fragrances button { width: 100%; min-height: 44px; padding: var(--space-2xs); border: 0; background: transparent; text-align: start; overflow-wrap: anywhere; }
  .accord-fragrances button:hover { text-decoration: underline; }
  .note-suggestions-list li + li { border-top: 1px solid var(--color-rule); }
  .wishlist-count { color: var(--color-accent); font-size: var(--text-xs); }

  .dashboard-empty { display: flex; align-items: flex-start; gap: var(--space-md); padding-block: var(--space-sm); }
  .dashboard-empty .bottle-art { width: 60px; }
  .dashboard-empty p { margin: var(--space-2xs) 0 var(--space-sm); }
  .journal-links { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); margin-top: var(--space-md); padding: var(--space-2xs); }
  .journal-links button { display: flex; align-items: center; gap: var(--space-sm); padding: var(--space-md); border: 0; border-radius: calc(var(--radius-card) - 4px); background: transparent; font-weight: 650; text-align: start; }
  .journal-links button > span { flex: 1; }
  .journal-links button > :global(svg:first-child) { color: var(--color-accent); }
  small { display: block; line-height: 1.5; font-weight: 400; }

  @media (max-width: 62rem) {
    .dashboard .heading h1 { font-size: 2.75rem; }
  }
  @media (max-width: 46rem) {
    .dashboard-columns { grid-template-columns: minmax(0, 1fr); }
    .dashboard .heading { align-items: start; }
    .dashboard .heading h1 { font-size: 2.375rem; }
    .shelf-lens { display: grid; gap: var(--space-xs); min-height: 0; padding: var(--space-sm); }
    .shelf-icon { width: 34px; }
    .shelf-icon > :global(svg) { width: 19px; }
    .shelf-arrow { display: none; }
  }
  @media (max-width: 30rem) {
    .dashboard-hero { gap: var(--space-lg); padding: var(--space-md); }
    .shelf-overview { gap: 6px; }
    .shelf-lens { padding: 8px; }
    .shelf-summary { font-size: var(--text-xs); }
    .shelf-summary strong { font-size: 1.5rem; }
    .shelf-light::before, .shelf-light::after { right: -35%; width: 110%; }
    .dashboard-pane { padding: var(--space-md); }
    .journal-links { grid-template-columns: minmax(0, 1fr); }
    .recent-fragrance {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr) auto;
      gap: 4px var(--space-xs);
    }
    .recent-fragrance .bottle-art { grid-row: span 2; width: 42px; }
    .shelf-name { grid-column: 2; justify-self: start; padding: 1px 7px; }
    .recent-fragrance > :global(svg:last-child) { grid-area: 1 / 3 / span 2; }
    .dashboard-empty { gap: var(--space-sm); }
    .dashboard-empty .bottle-art { width: 38px; }
    .dashboard-empty .bottle-art > :global(svg) { width: 22px; }
    .dashboard-empty .back-button { white-space: normal; }
  }
  @media (max-width: 22rem) {
    .shelf-lens { border-radius: var(--radius-input); }
    .recent-fragrance { gap: var(--space-xs); }
  }

  @media (prefers-reduced-transparency: reduce), (forced-colors: active) {
    .shelf-light { display: none; }
  }
</style>
