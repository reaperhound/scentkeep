<script lang="ts">
  import AsyncImage from '$lib/AsyncImage.svelte';
  import type { Fragrance } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';
  let { entries, noteCount, loading, error, onAdd, onShelf, onOpen, onBrands, onNotes, onSettings }: {
    entries: Fragrance[]; noteCount: number; loading: boolean; error: string;
    onAdd: () => void; onShelf: (shelf: Fragrance['shelf']) => void; onOpen: (item: Fragrance) => void;
    onBrands: () => void; onNotes: () => void; onSettings: () => void;
  } = $props();
  const shelves = [
    { shelf: 'Collection', label: 'Owned', icon: 'collection' },
    { shelf: 'Wishlist', label: 'Wishlist', icon: 'wishlist' },
    { shelf: 'Empties', label: 'Empties', icon: 'empties' }
  ] as const;
  const recent = $derived([...entries].sort((a, b) => (b.createdAt ?? '').localeCompare(a.createdAt ?? '') || (b.id ?? 0) - (a.id ?? 0)).slice(0, 5));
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
  <div class="heading">
    <div><h1>Dashboard</h1><p>Your fragrance journal, at a glance.</p></div>
    <button class="primary-button" onclick={onAdd}><NavIcon name="add" size={18} />Add fragrance</button>
  </div>
  {#if error}<div class="message error" role="alert">{error}</div>{/if}
  {#if loading}
    <p class="dashboard-loading" role="status">Loading your fragrance journal…</p>
  {:else}
    <nav class="shelf-overview" aria-label="Your fragrance shelves">
      {#each shelves as shelf}
        <button onclick={() => onShelf(shelf.shelf)}>
          <NavIcon name={shelf.icon} size={22} /><span>{shelf.label}</span>
          <strong>{entries.filter((item) => item.shelf === shelf.shelf).length}</strong><NavIcon name="forward" size={18} />
        </button>
      {/each}
    </nav>
    <div class="dashboard-columns">
      <section aria-labelledby="recent-title">
        <div class="section-heading"><h2 id="recent-title">Recently added</h2><button class="back-button" onclick={() => onShelf('Collection')}>View collection <NavIcon name="forward" size={16} /></button></div>
        {#if recent.length}
          <div class="recent-list">
            {#each recent as item (item.id)}
              <button class="recent-fragrance" onclick={() => onOpen(item)}>
                <span class="bottle-art">{#if item.imageUrl}<AsyncImage src={item.imageUrl} />{:else}<NavIcon name="bottle" size={30} />{/if}</span>
                <span class="fragrance-copy"><strong>{item.name}</strong><span>{item.brand}</span></span>
                <span class="shelf-name">{item.shelf === 'Collection' ? 'Owned' : item.shelf}</span><NavIcon name="forward" size={16} />
              </button>
            {/each}
          </div>
        {:else}
          <div class="empty-state dashboard-empty"><div class="empty-icon"><NavIcon name="bottle" size={40} /></div><h3>Start your scent journal</h3><p>Add a fragrance you own, want to try, or have finished.</p><button class="primary-button" onclick={onAdd}>Add your first fragrance</button></div>
        {/if}
      </section>
      <section aria-labelledby="brands-title">
        <div class="section-heading"><h2 id="brands-title">Your brands</h2><button class="back-button" onclick={onBrands}>Browse {brands.length} <NavIcon name="forward" size={16} /></button></div>
        <p class="section-description">The brands most represented in your journal.</p>
        {#if brands.length}
          <ol class="brand-ranking">
            {#each brands.slice(0, 5) as brand}
              <li><span>{brand.name}</span><strong>{brand.count} <span>{brand.count === 1 ? 'fragrance' : 'fragrances'}</span></strong></li>
            {/each}
          </ol>
        {:else}<p class="section-description">Your brands will appear when you add a fragrance.</p>{/if}
        <div class="journal-links">
          <button onclick={onNotes}><NavIcon name="notes" /><span>Perfume notes<small>{noteCount} notes in your library</small></span><NavIcon name="forward" size={16} /></button>
          <button onclick={onSettings}><NavIcon name="settings" /><span>Settings &amp; backups<small>Manage connections and saved data</small></span><NavIcon name="forward" size={16} /></button>
        </div>
      </section>
    </div>
  {/if}
</div>

<style>
  .dashboard .heading { display: flex; flex-wrap: wrap; justify-content: space-between; gap: var(--space-md); }
  .shelf-overview { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); margin: var(--space-xl) 0; border: 1px solid var(--color-rule); border-radius: var(--radius-input); overflow: hidden; background: var(--color-card); }
  .shelf-overview button { display: flex; align-items: center; gap: var(--space-sm); padding: var(--space-lg); border: 0; background: transparent; text-align: left; min-width: 0; }
  .shelf-overview button + button { border-left: 1px solid var(--color-rule); }
  .shelf-overview strong { margin-left: auto; font-size: var(--text-lg); font-variant-numeric: tabular-nums; }
  .dashboard-columns { display: grid; grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr); gap: var(--space-xl); }
  .dashboard-columns section { min-width: 0; }
  .section-heading { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: var(--space-sm); margin-bottom: var(--space-md); }
  h2 { font-family: var(--font-display); font-size: var(--text-xl); line-height: 1.3; }
  .section-description, .dashboard-loading { color: var(--color-muted); line-height: 1.6; }
  .recent-fragrance { display: flex; align-items: center; gap: var(--space-sm); width: 100%; padding: var(--space-sm) 0; border: 0; border-bottom: 1px solid var(--color-rule); background: transparent; text-align: left; }
  .bottle-art { display: grid; place-items: center; flex: 0 0 58px; height: 72px; background: var(--color-paper-2); border-radius: var(--radius-input); }
  .fragrance-copy { display: grid; gap: var(--space-2xs); flex: 1; min-width: 0; overflow-wrap: anywhere; }
  .fragrance-copy > span, .shelf-name, small { font-size: var(--text-xs); color: var(--color-muted); }
  .shelf-name { flex-shrink: 0; }
  .brand-ranking { list-style: none; padding: 0; margin: var(--space-sm) 0 var(--space-xl); }
  .brand-ranking li { display: flex; justify-content: space-between; align-items: baseline; gap: var(--space-sm); padding: var(--space-md) 0; border-bottom: 1px solid var(--color-rule); overflow-wrap: anywhere; }
  .brand-ranking strong { white-space: nowrap; font-variant-numeric: tabular-nums; }
  .brand-ranking strong span { font-size: var(--text-xs); font-weight: normal; color: var(--color-muted); }
  .journal-links { display: grid; gap: var(--space-sm); margin-top: var(--space-xl); }
  .journal-links button { display: flex; align-items: center; gap: var(--space-sm); width: 100%; padding: var(--space-md); background: var(--color-card); border: 1px solid var(--color-rule); border-radius: var(--radius-input); text-align: left; }
  .journal-links button > span { flex: 1; }
  small { display: block; margin-top: var(--space-2xs); line-height: 1.5; }
  .dashboard-empty { align-items: start; }
  .dashboard-empty p { line-height: 1.6; }
  .shelf-overview button:hover, .recent-fragrance:hover, .journal-links button:hover { background-color: var(--color-paper-2); }
  .shelf-overview button:focus-visible { outline: 2px solid var(--color-focus); outline-offset: -3px; }
  @media (max-width: 1000px) { .dashboard-columns { grid-template-columns: 1fr; } .shelf-overview button { padding: var(--space-md); } }
  @media (max-width: 540px) { .shelf-overview { grid-template-columns: 1fr; } .shelf-overview button { min-height: 56px; } .shelf-overview button + button { border-left: 0; border-top: 1px solid var(--color-rule); } .shelf-name { display: none; } }
</style>
