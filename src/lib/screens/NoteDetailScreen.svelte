<script lang="ts">
  import ListingSortMenu from '$lib/ListingSortMenu.svelte';
  import { compareByDate, type ListingSort } from '$lib/date-sort';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import type { Fragrance, NoteImage, NoteUsage } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';

  let { note, info, entries, usage, loading, loadError, pairing = $bindable(), backLabel, onBack, onRetry, onOpenFragrance }: {
    note: string;
    info: NoteImage | undefined;
    entries: Fragrance[];
    usage: NoteUsage | null;
    loading: boolean;
    loadError: string;
    pairing: string;
    backLabel: string;
    onBack: () => void;
    onRetry: () => void;
    onOpenFragrance: (fragrance: Fragrance) => void;
  } = $props();

  let sort = $state<ListingSort>('default');
  const id = $props.id();
  const entriesById = $derived(new Map(entries.map((fragrance) => [fragrance.id, fragrance])));
  const positionsById = $derived(new Map(usage?.fragrances.map(({ id, positions }) => [id, positions])));
  const activePairing = $derived(usage?.pairings.find(({ name }) => name === pairing));
  const visibleFragranceIds = $derived(
    [...(activePairing?.fragranceIds ?? usage?.fragrances.map(({ id }) => id) ?? [])]
      .sort((a, b) => compareByDate(entriesById.get(a) ?? {}, entriesById.get(b) ?? {}, sort))
  );

  function fragranceCount(count: number) {
    return `${count} ${count === 1 ? 'fragrance' : 'fragrances'}`;
  }

  function clearPairing() {
    document.querySelector<HTMLButtonElement>(`[aria-controls="${id}-fragrances"][aria-pressed="true"]`)?.focus({ preventScroll: true });
    pairing = '';
  }
</script>

<article class="page-content note-detail" aria-labelledby={`${id}-title`}>
  <button class="back-button" type="button" onclick={onBack}><NavIcon name="back" size={18} />{backLabel}</button>

  <header class="heading note-heading">
    <div class="note-image">
      {#if info?.imageUrl}
        <AsyncImage src={info.imageUrl} alt="" fallback="notes" />
      {:else}
        <NavIcon name="notes" size={36} />
      {/if}
    </div>
    <div>
      <h1 id={`${id}-title`} tabindex="-1" data-note-heading>{note}</h1>
      {#if usage && !loading && !loadError}
        <p>Found in {fragranceCount(usage.fragrances.length)} across your shelves</p>
      {/if}
      {#if info?.categories.length}
        <div class="note-categories" aria-label="Note categories">
          {#each info.categories as category}<span>{category}</span>{/each}
        </div>
      {/if}
    </div>
  </header>

  {#if loadError}
    <div class="message error" role="alert">{loadError}</div>
    <button type="button" class="back-button" onclick={onRetry}>Retry</button>
  {:else if loading || !usage}
    <p role="status">Loading saved fragrances…</p>
  {:else}
    <div class="note-relationships">
      <section aria-labelledby={`${id}-pairings`}>
        <h2 id={`${id}-pairings`}>Often paired with</h2>
        {#if usage.pairings.length}
          <ul class="relationship-list">
            {#each usage.pairings as { name, fragranceIds } (name)}
              <li>
                <button class="relationship-row" type="button" aria-pressed={activePairing?.name === name} aria-controls={`${id}-fragrances`} onclick={() => pairing = pairing === name ? '' : name}>
                  <span class="row-name">{name}</span>
                  <span class="pairing-count">{fragranceIds.length} of {usage.fragrances.length}</span>
                </button>
              </li>
            {/each}
          </ul>
          <p class="section-description">Select a note to see the fragrances they share.</p>
        {:else}
          <p class="section-description">Pairings appear when two or more fragrances share this note and another note.</p>
        {/if}
      </section>

      <section id={`${id}-fragrances`} aria-labelledby={`${id}-fragrances-title`}>
        <h2 id={`${id}-fragrances-title`}>Fragrances with {note}</h2>
        {#if usage.fragrances.length}
          <div class="filter-status" class:filtered={!!activePairing}>
            <p class="section-description" class:visually-hidden={!activePairing} aria-live="polite">
              {#if activePairing}
                {fragranceCount(activePairing.fragranceIds.length)} also contain {activePairing.name}.
              {:else}
                Showing all {fragranceCount(usage.fragrances.length)} with {note}.
              {/if}
            </p>
            {#if activePairing}
              <button class="clear-pairing" type="button" onclick={clearPairing}>Clear filter</button>
            {/if}
          </div>
          <div class="library-toolbar">
            <ListingSortMenu label="Sort fragrances with this note" bind:value={sort} defaultLabel="Default order" />
          </div>
          <ul class="fragrance-grid note-fragrance-grid">
            {#each visibleFragranceIds as fragranceId (fragranceId)}
              {@const fragrance = entriesById.get(fragranceId)}
              {#if fragrance}
                <li class="fragrance-card">
                  <div class="fragrance-info">
                    <h3><button type="button" class="fragrance-open" onclick={() => onOpenFragrance(fragrance)}>{fragrance.name}</button></h3>
                    <div class="fragrance-byline">{fragrance.brand}</div>
                  </div>
                  <div class="fragrance-art" aria-hidden="true">
                    {#if fragrance.imageUrl}
                      <AsyncImage src={fragrance.imageUrl} loading="lazy" />
                    {:else}
                      <NavIcon name="bottle" size={46} />
                    {/if}
                  </div>
                  <div class="fragrance-footer">
                    <span>{fragrance.shelf}</span>
                    <span>{positionsById.get(fragranceId)?.join(' / ')}</span>
                  </div>
                </li>
              {/if}
            {/each}
          </ul>
        {:else}
          <p class="section-description">Add {note} to a fragrance’s top, heart, or base notes and it will appear here.</p>
        {/if}
      </section>
    </div>
  {/if}
</article>

<style>
  .note-heading {
    display: grid;
    grid-template-columns: minmax(56px, 100px) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-md);
    margin-block: var(--space-lg) var(--space-xl);
  }

  .note-heading h1, h2, .section-description, .row-name {
    overflow-wrap: anywhere;
  }

  .note-heading p, .section-description { color: var(--color-ink); }
  .note-heading .note-categories span { background: var(--color-paper-2); color: var(--color-ink); }

  .note-image {
    position: relative;
    display: grid;
    place-items: center;
    overflow: hidden;
    background: var(--color-paper-2);
    color: var(--color-muted);
    aspect-ratio: 1;
    border-radius: var(--radius-card);
  }

  .note-image :global(img) { width: 100%; height: 100%; object-fit: contain; }

  .note-relationships {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
    align-items: start;
    gap: var(--space-xl);
  }

  h2 { font: 700 var(--text-lg)/1.2 var(--font-display); }
  .section-description { margin-block: var(--space-xs) 0; font-size: var(--text-sm); }
  .filter-status { margin-top: var(--space-md); }
  .filter-status.filtered { display: flex; align-items: baseline; justify-content: space-between; gap: var(--space-sm); margin-top: 0; }

  .relationship-list {
    margin: var(--space-md) 0 0;
    padding: 0;
    overflow: clip;
    list-style: none;
    border: 1px solid var(--color-rule);
    border-radius: var(--radius-card);
    background: var(--color-card);
  }

  .relationship-list li + li { border-top: 1px solid var(--color-rule); }

  .relationship-row {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-sm);
    width: 100%;
    min-height: 48px;
    padding: var(--space-sm) var(--space-md);
    border: 0;
    background: transparent;
    color: var(--color-ink);
    text-align: left;
    font: inherit;
    cursor: pointer;
  }

  .relationship-row:hover { background: var(--color-paper-2); }
  .relationship-row[aria-pressed="true"] { background: var(--color-accent-wash); }
  .relationship-row[aria-pressed="true"] .row-name { color: var(--color-accent); }
  .relationship-row:focus-visible { outline: 2px solid var(--color-focus); outline-offset: -3px; }
  .row-name { font-weight: 650; }
  .pairing-count { color: var(--color-muted); font-size: var(--text-sm); font-variant-numeric: tabular-nums; }

  .note-fragrance-grid {
    list-style: none;
    margin: 0;
    padding-inline: 0;
  }
  .note-fragrance-grid h3 { font: 700 var(--text-md)/1.2 var(--font-display); }
  .note-fragrance-grid .fragrance-footer {
    flex-wrap: wrap;
    gap: 0 var(--space-xs);
    color: var(--color-ink-2);
    font-size: var(--text-xs);
    overflow-wrap: anywhere;
  }

  @media (width > 600px) {
    .note-fragrance-grid.fragrance-grid { grid-template-columns: repeat(auto-fill, minmax(min(100%, 10rem), 1fr)); }
  }

  .clear-pairing {
    min-height: 44px;
    flex-shrink: 0;
    border: 0;
    background: transparent;
    color: var(--color-ink);
    text-decoration: underline;
    text-underline-offset: .15em;
    cursor: pointer;
  }

  @media (width <= 52rem) {
    .note-relationships { grid-template-columns: minmax(0, 1fr); gap: var(--space-lg); }
  }

  @media (width <= 34rem) {
    .note-heading { grid-template-columns: 64px minmax(0, 1fr); }
    .relationship-row { padding-inline: var(--space-sm); }
  }
</style>
