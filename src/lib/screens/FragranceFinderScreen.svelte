<script lang="ts">
  import ListingSortMenu from '$lib/ListingSortMenu.svelte';
  import { compareByDate, type ListingSort } from '$lib/date-sort';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import NavIcon from '$lib/NavIcon.svelte';
  import type { Fragrance, FragranceAccordIndex } from '$lib/backend';

  type Kind = 'note' | 'accord';
  type Criterion = { key: string; label: string; kind: Kind };
  type Option = Criterion & { count: number };
  const PAGE_SIZE = 12;

  let { entries, accords, accordLoading, accordError, loading, loadError, onRetry, onRetryAccords, onOpen }: {
    entries: Fragrance[];
    accords: FragranceAccordIndex;
    accordLoading: boolean;
    accordError: string;
    loading: boolean;
    loadError: string;
    onRetry: () => void;
    onRetryAccords: () => void;
    onOpen: (fragrance: Fragrance) => void;
  } = $props();

  let kind = $state<Kind>('note');
  let query = $state('');
  let searchInput = $state<HTMLInputElement>();
  let selected = $state<Criterion[]>([]);
  let limit = $state(PAGE_SIZE);
  let sort = $state<ListingSort>('default');
  $effect(() => {
    sort;
    limit = PAGE_SIZE;
  });

  const profiles = $derived(entries.map((fragrance) => {
    const notes = new Map<string, string>();
    for (const raw of [...fragrance.topNotes, ...fragrance.heartNotes, ...fragrance.baseNotes]) {
      const label = raw.trim();
      if (label) notes.set(label.toLowerCase(), label);
    }
    return {
      fragrance,
      notes,
      accords: new Map((fragrance.id === undefined ? [] : accords[fragrance.id] ?? []).map((accord) => [accord.key, accord]))
    };
  }));

  const options = $derived.by(() => {
    const groups = { note: new Map<string, Option>(), accord: new Map<string, Option>() };
    for (const profile of profiles) {
      for (const [key, label] of profile.notes) countOption(groups.note, { kind: 'note', key, label });
      for (const { key, label } of profile.accords.values()) countOption(groups.accord, { kind: 'accord', key, label });
    }
    return groups;
  });

  function countOption(group: Map<string, Option>, criterion: Criterion) {
    const option = group.get(criterion.key);
    if (option) option.count += 1;
    else group.set(criterion.key, { ...criterion, count: 1 });
  }

  const candidates = $derived.by(() => {
    const text = query.trim().toLowerCase();
    const selectedKeys = new Set(selected.filter((item) => item.kind === kind).map((item) => item.key));
    return [...options[kind].values()]
      .filter(({ key }) => key.includes(text) && !selectedKeys.has(key))
      .sort((a, b) => Number(b.key.startsWith(text)) - Number(a.key.startsWith(text)) ||
        b.count - a.count || a.label.localeCompare(b.label));
  });

  const matches = $derived(selected.length ? profiles.filter((profile) =>
    selected.every((item) => item.kind === 'note' ? profile.notes.has(item.key) : profile.accords.has(item.key))
  ).sort((a, b) => compareByDate(a.fragrance, b.fragrance, sort) || a.fragrance.name.localeCompare(b.fragrance.name) || a.fragrance.brand.localeCompare(b.fragrance.brand)) : []);

  const needsAccords = $derived(selected.some((item) => item.kind === 'accord'));

  function switchKind(next: Kind) {
    if (kind === next) return;
    kind = next;
    query = '';
  }

  function addCriterion({ kind, key, label }: Criterion) {
    if (selected.some((item) => item.kind === kind && item.key === key)) return;
    selected = [...selected, { kind, key, label }];
    limit = PAGE_SIZE;
    query = '';
    searchInput?.focus();
  }

  function removeCriterion(criterion: Criterion) {
    selected = selected.filter((item) => item.kind !== criterion.kind || item.key !== criterion.key);
    limit = PAGE_SIZE;
    searchInput?.focus();
  }

  function clearCriteria() {
    selected = [];
    query = '';
    limit = PAGE_SIZE;
    searchInput?.focus();
  }
</script>

<section class="page-content finder" aria-labelledby="finder-title">
  <header class="heading">
    <div>
      <h1 id="finder-title" tabindex="-1">Fragrance Finder</h1>
      <p>Find saved perfumes that share your selected notes and accords.</p>
    </div>
  </header>

  {#if loadError}
    <div class="message error" role="alert">{loadError}</div>
    <button class="back-button" type="button" onclick={onRetry}>Retry</button>
  {:else if loading}
    <p role="status">Loading saved fragrances…</p>
  {:else if !entries.length}
    <div class="empty-state"><h2>No saved fragrances</h2><p>Add a fragrance with perfume notes to start matching.</p></div>
  {:else}
    <div class="finder-layout">
      <section class="glass-panel picker" aria-labelledby="finder-add">
        <h2 id="finder-add">Add to your search</h2>
        <div class="kind-switch" role="group" aria-label="Search by">
          <button type="button" aria-pressed={kind === 'note'} onclick={() => switchKind('note')}>Notes</button>
          <button type="button" aria-pressed={kind === 'accord'} onclick={() => switchKind('accord')}>Accords</button>
        </div>
        <form class="search-box" onsubmit={(event) => {
          event.preventDefault();
          if (candidates.length === 1 && (kind === 'note' || (!accordLoading && !accordError))) addCriterion(candidates[0]);
        }}>
          <NavIcon name="search" size={18} />
          <input type="search" bind:this={searchInput} bind:value={query} aria-label={kind === 'note' ? 'Search notes' : 'Search accords'} placeholder={kind === 'note' ? 'Search notes…' : 'Search accords…'} />
        </form>

        {#if kind === 'accord' && accordLoading}
          <p class="quiet" role="status">Loading accords…</p>
        {:else if kind === 'accord' && accordError}
          <p class="quiet" role="alert">Could not load accords. {accordError}</p>
          <button class="back-button" type="button" onclick={onRetryAccords}>Retry accords</button>
        {:else if candidates.length}
          <ul class="picker-options" aria-label={kind === 'note' ? 'Available notes' : 'Available accords'}>
            {#each candidates as option (option.key)}
              <li>
                <button type="button" onclick={() => addCriterion(option)}>
                  <span>{option.label}</span>
                  <span class="option-count" title="Saved fragrances">{option.count}</span>
                  <NavIcon name="add" size={17} />
                </button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="quiet" role="status">{query.trim() ? 'No options match your search.' : 'No more options to add.'}</p>
        {/if}
      </section>

      <section class="results" aria-labelledby="finder-results">
        <div class="results-heading">
          <h2 id="finder-results">Matching fragrances</h2>
          {#if selected.length}
            <button type="button" class="back-button" onclick={clearCriteria}>Clear all</button>
          {/if}
        </div>

        {#if selected.length}
          <ul class="criteria" aria-label="Active search filters">
            {#each selected as item (`${item.kind}:${item.key}`)}
              <li>
                <button type="button" aria-label={`Remove ${item.label} ${item.kind}`} onclick={() => removeCriterion(item)}>
                  <span><small>{item.kind === 'note' ? 'Note' : 'Accord'}</small> {item.label}</span>
                  <NavIcon name="close" size={16} />
                </button>
              </li>
            {/each}
          </ul>
        {/if}

        {#if !selected.length}
          <div class="empty-state"><h3>Start with a note or accord</h3><p>Add more to find perfumes that match them all.</p></div>
        {:else if needsAccords && accordLoading}
          <p role="status">Loading accords…</p>
        {:else if needsAccords && accordError}
          <p role="alert">Could not load accords. {accordError}</p>
          <button class="back-button" type="button" onclick={onRetryAccords}>Retry accords</button>
        {:else}
          <div class="library-toolbar">
            <p class="quiet result-count" role="status">{matches.length} {matches.length === 1 ? 'match' : 'matches'}</p>
            {#if matches.length}
              <ListingSortMenu label="Sort matching fragrances" bind:value={sort} defaultLabel="Name A–Z" />
            {/if}
          </div>
          {#if matches.length}
            <ul class="result-list">
              {#each matches.slice(0, limit) as { fragrance, accords: matchingAccords } (fragrance.id ?? fragrance)}
                <li class="result">
                  <div class="result-image" aria-hidden="true">
                    {#if fragrance.imageUrl}
                      <AsyncImage src={fragrance.imageUrl} loading="lazy" />
                    {:else}
                      <NavIcon name="bottle" size={26} />
                    {/if}
                  </div>
                  <div class="result-copy">
                    <h3><button type="button" id={`finder-result-${fragrance.id}`} onclick={() => onOpen(fragrance)}>{fragrance.name}</button></h3>
                    <p class="quiet">{fragrance.brand}</p>
                    {#if needsAccords}
                      <dl class="accord-evidence">
                        {#each selected.filter((item) => item.kind === 'accord') as item (item.key)}
                          {@const accord = matchingAccords.get(item.key)}
                          {#if accord}
                            <div><dt>{accord.label}</dt><dd>{accord.contributingNotes.join(', ')}</dd></div>
                          {/if}
                        {/each}
                      </dl>
                    {/if}
                  </div>
                  <span class="result-shelf">{fragrance.shelf}</span>
                </li>
              {/each}
            </ul>
            {#if matches.length > limit}
              <button class="back-button more-results" type="button" onclick={() => limit += PAGE_SIZE}>Show more</button>
            {/if}
          {:else}
            <div class="empty-state"><h3>No fragrances match every filter</h3><p>Remove a filter to broaden your search.</p></div>
          {/if}
        {/if}
      </section>
    </div>
  {/if}
</section>

<style>
  /* Hallmark v2.0.0 | shape: app screen | theme: Scentkeep | material: saved fragrances */
  /* Keep the query and its evidence visible together. */
  .finder-layout {
    display: grid;
    grid-template-columns: minmax(0, 19rem) minmax(0, 1fr);
    gap: var(--space-xl);
    align-items: start;
  }

  h1, h2, h3 { min-width: 0; overflow-wrap: break-word; text-wrap: balance; }
  .picker { display: grid; gap: var(--space-sm); padding: var(--space-md); }
  .picker h2, .results h2 { font-size: var(--text-lg); }
  .kind-switch { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-xs); }
  .finder button:focus-visible { outline: 2px solid var(--color-focus); outline-offset: 2px; }
  .finder button:active:not(:disabled) { transform: translateY(1px); }
  .finder button:disabled { opacity: .55; cursor: not-allowed; }
  .finder .search-box:focus-within { outline: 2px solid var(--color-focus); outline-offset: 2px; }
  .kind-switch button, .criteria button {
    min-height: 44px;
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--glass-hover);
    color: var(--color-ink);
  }
  .kind-switch button[aria-pressed='true'], .criteria button { background: var(--color-accent-wash); color: var(--color-accent); }
  .picker .search-box { width: 100%; }
  .picker-options, .criteria, .result-list { list-style: none; margin: 0; padding: 0; }
  .picker-options { max-height: 17rem; overflow-y: auto; scrollbar-gutter: stable; }
  .picker-options button {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-xs);
    width: 100%;
    min-height: 44px;
    padding: var(--space-xs) var(--space-sm);
    text-align: left;
    overflow-wrap: anywhere;
    border: 0;
    border-bottom: 1px solid var(--color-rule);
    background: transparent;
  }
  .picker-options button:hover, .criteria button:hover { background: var(--glass-hover); }
  .picker-options button:focus-visible { outline-offset: -2px; }
  .quiet, .option-count, .result-shelf, .criteria small { color: var(--color-muted); font-size: var(--text-sm); }
  .option-count { font-variant-numeric: tabular-nums; }

  .results-heading, .criteria { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs) var(--space-sm); }
  .results-heading { justify-content: space-between; min-height: 44px; margin-bottom: var(--space-sm); }
  .criteria { margin-bottom: var(--space-md); }
  .criteria li { min-width: 0; max-width: 100%; }
  .criteria button { display: flex; align-items: center; gap: var(--space-xs); padding: 0 var(--space-sm); text-align: left; overflow-wrap: anywhere; }
  .criteria small { margin-inline-end: var(--space-xs); }
  .result-count { margin-bottom: var(--space-xs); font-variant-numeric: tabular-nums; }
  .result {
    position: relative;
    display: grid;
    grid-template-columns: 56px minmax(0, 1fr) auto;
    gap: var(--space-sm);
    align-items: start;
    padding-block: var(--space-sm);
    border-bottom: 1px solid var(--color-rule);
  }
  .result:first-child { border-top: 1px solid var(--color-rule); }
  .result:hover { background: var(--glass-hover); }
  .result-image {
    position: relative;
    display: grid;
    place-items: center;
    width: 56px;
    height: 62px;
    padding: var(--space-xs);
    border-radius: var(--radius-input);
    background: var(--glass-hover);
    color: var(--color-muted);
  }
  .result-image :global(img) { width: 100%; height: 100%; min-height: 0; object-fit: contain; }
  .result-copy h3 { font-size: var(--text-md); }
  .result-copy button { padding: 0; border: 0; background: transparent; color: inherit; text-align: left; }
  .result-copy button::after { content: ''; position: absolute; inset: 0; }
  .result-copy button:hover { color: var(--color-accent); }
  .result-shelf { padding-top: 2px; }
  .accord-evidence { display: grid; gap: var(--space-xs); margin-top: var(--space-xs); font-size: var(--text-sm); }
  .accord-evidence div { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 var(--space-xs); overflow-wrap: anywhere; }
  .accord-evidence dt { font-weight: 600; }
  .accord-evidence dd { margin: 0; color: var(--color-muted); }
  .more-results { margin-top: var(--space-md); }

  @media (max-width: 720px) {
    .finder-layout { grid-template-columns: minmax(0, 1fr); gap: var(--space-lg); }
    .picker-options { max-height: 10rem; }
    .result { grid-template-columns: 56px minmax(0, 1fr); }
    .result-shelf { grid-column: 2; padding: 0; }
  }
</style>
