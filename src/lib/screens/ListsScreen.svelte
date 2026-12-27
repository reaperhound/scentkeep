<script lang="ts">
  import ListingSortMenu from '$lib/ListingSortMenu.svelte';
  import { compareByDate, type ListingSort } from '$lib/date-sort';
  import { onMount, tick } from 'svelte';
  import { backend, type CustomList, type Fragrance, type ListEdit } from '$lib/backend';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import NavIcon from '$lib/NavIcon.svelte';

  let { entries, selected = $bindable(''), onOpen }: {
    entries: Fragrance[]; selected: string; onOpen: (entry: Fragrance) => void;
  } = $props();

  let lists = $state<CustomList[]>([]);
  let loading = $state(true);
  let loadError = $state('');
  let busy = $state(false);
  let error = $state('');
  let editing = $state(false);
  let search = $state('');
  let listSort = $state<ListingSort>('default');
  let fragranceSort = $state<ListingSort>('default');
  const visibleLists = $derived([...lists].sort((a, b) => compareByDate(a, b, listSort)));
  let dialog: HTMLDialogElement;
  let nameInput = $state<HTMLInputElement>();
  let dialogAction = $state<'create' | 'rename' | 'delete'>('create');
  let draft = $state('');
  let dialogError = $state('');
  let heading: HTMLHeadingElement;

  const current = $derived(lists.find(list => list.name === selected));
  const byMember = $derived(new Map(entries.map(entry => [JSON.stringify([entry.name, entry.brand]), entry])));
  const memberKeys = $derived(new Set(current?.members.map(pair => JSON.stringify(pair))));
  const term = $derived(search.trim().toLocaleLowerCase());
  const visible = $derived(entries.filter(entry =>
    (editing || memberKeys.has(JSON.stringify([entry.name, entry.brand]))) &&
    (!term || (entry.name + ' ' + entry.brand).toLocaleLowerCase().includes(term))
  ).sort((a, b) => compareByDate(a, b, fragranceSort)));

  function coverImages(list: CustomList) {
    const images: string[] = [];
    for (const pair of list.members) {
      const src = byMember.get(JSON.stringify(pair))?.imageUrl;
      if (src) images.push(src);
      if (images.length === 3) break;
    }
    return images;
  }

  const countText = (n: number) => n === 1 ? '1 fragrance' : n + ' fragrances';

  onMount(load);
  async function load() {
    loading = true;
    loadError = '';
    try {
      lists = await backend.customLists();
      if (!lists.some(list => list.name === selected)) selected = '';
    } catch (e) { loadError = String(e); }
    finally { loading = false; }
  }

  async function openList(name: string, edit = false) {
    selected = name;
    editing = edit;
    search = '';
    error = '';
    await tick();
    heading?.focus();
  }

  async function showDialog(action: typeof dialogAction) {
    dialogAction = action;
    draft = action === 'rename' ? selected : '';
    dialogError = '';
    await tick();
    dialog.showModal();
    if (action !== 'delete') nameInput?.focus();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    busy = true;
    dialogError = '';
    const action = dialogAction;
    const name = draft.trim();
    const edit: ListEdit = action === 'rename' ? { action, name } : { action };
    try {
      lists = await backend.editList(action === 'create' ? name : selected, edit);
      dialog.close();
      await openList(action === 'delete' ? '' : name, action !== 'delete');
    } catch (e) { dialogError = String(e); }
    finally { busy = false; }
  }

  async function toggleMember(entry: Fragrance, event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    if (entry.id === undefined) return;
    busy = true;
    error = '';
    try {
      lists = await backend.editList(selected, { action: 'member', id: entry.id, included: input.checked });
    } catch (e) {
      input.checked = memberKeys.has(JSON.stringify([entry.name, entry.brand]));
      error = String(e);
    } finally { busy = false; }
  }
</script>

<div class="page-content lists-page">
  <div class="heading">
    <div>
      <h1 tabindex="-1" bind:this={heading}>{current?.name ?? 'Custom lists'}</h1>
      <p>{current ? countText(current.members.length) : 'Group fragrances from any shelf into your own lists.'}</p>
    </div>
    {#if current}
      <button class={editing ? 'primary-button' : 'back-button'} disabled={busy} onclick={() => { editing = !editing; search = ''; }}>
        <NavIcon name={editing ? 'check' : 'edit'} size={18} />{editing ? 'Done' : 'Edit list'}
      </button>
    {:else if lists.length}
      <button class="primary-button" onclick={() => showDialog('create')}><NavIcon name="add" size={18} />Create list</button>
    {/if}
  </div>

  {#if loading}
    <div class="empty-state" role="status">Loading lists…</div>
  {:else if loadError}
    <div class="message error" role="alert">Could not load your lists. {loadError}</div>
    <button class="back-button" onclick={load}><NavIcon name="refresh" size={18} />Try again</button>
  {:else if !lists.length}
    <section class="empty-state collection-welcome">
      <div class="empty-copy"><h2>No lists yet</h2><p>Start with a season, an occasion, or a few favourites.</p>
        <button class="primary-button" onclick={() => showDialog('create')}>Create your first list <NavIcon name="forward" size={18} /></button>
      </div>
      <div class="empty-art" aria-hidden="true"><span><NavIcon name="library" size={68} /></span></div>
    </section>
  {:else if !current}
    <div class="library-toolbar">
      <ListingSortMenu label="Sort custom lists" bind:value={listSort} defaultLabel="Name A–Z" />
    </div>
    <ul class="list-index" aria-label="Your lists">
      {#each visibleLists as list (list.name)}
        {@const images = coverImages(list)}
        <li><button class="glass-panel index-card" onclick={() => openList(list.name)}>
          <span class="cover" aria-hidden="true">
            {#each images as src}<span class="cover-image"><AsyncImage {src} loading="lazy" /></span>
            {:else}<NavIcon name={list.members.length ? 'library' : 'list'} size={38} />{/each}
          </span>
          <span class="card-caption"><span class="card-text"><strong>{list.name}</strong><small>{countText(list.members.length)}</small></span>
            <NavIcon name="chevron-right" size={20} />
          </span>
        </button></li>
      {/each}
    </ul>
  {:else}
    {#if error}<div class="message error" role="alert">{error}</div>{/if}
    {#if editing || current.members.length}
      <div class="library-toolbar list-toolbar">
        <label class="search-box"><NavIcon name="search" size={18} /><input type="search" aria-label="Search fragrances" placeholder="Search fragrances or brands" bind:value={search} /></label>
        <ListingSortMenu label="Sort fragrances in list" bind:value={fragranceSort} defaultLabel="Default order" />
        {#if editing}
          <div class="list-actions">
            <button class="back-button" disabled={busy} onclick={() => showDialog('rename')}><NavIcon name="edit" size={16} />Rename</button>
            <button class="back-button danger" disabled={busy} onclick={() => showDialog('delete')}><NavIcon name="trash" size={16} />Delete list</button>
          </div>
        {/if}
      </div>
    {/if}
    {#if visible.length}
      <ul class="glass-panel member-list" aria-label={editing ? 'Choose fragrances for this list' : 'Fragrances in this list'}>
        {#each visible as entry (entry.id)}
          {#snippet label()}
            <span class="thumbnail" aria-hidden="true">
              {#if entry.imageUrl}<AsyncImage src={entry.imageUrl} loading="lazy" />{:else}<NavIcon name="bottle" size={24} />{/if}
            </span>
            <span class="card-text"><strong>{entry.name}</strong><small>{entry.brand}</small></span>
          {/snippet}
          <li>
            {#if editing}
              <label class="member-row">{@render label()}<input type="checkbox" disabled={busy} checked={memberKeys.has(JSON.stringify([entry.name, entry.brand]))} onchange={event => toggleMember(entry, event)} /></label>
            {:else}
              <button class="member-row" onclick={() => onOpen(entry)}>{@render label()}<NavIcon name="chevron-right" size={18} /></button>
            {/if}
          </li>
        {/each}
      </ul>
    {:else}
      <section class="empty-state">
        <NavIcon name={term ? 'search' : 'bottle'} size={36} />
        <h2>{term ? 'No matching fragrances' : editing ? 'No fragrances to add' : 'This list is empty'}</h2>
        {#if term}<button class="back-button" onclick={() => search = ''}>Clear search</button>
        {:else if editing}<p>Add a fragrance to one of your shelves first.</p>
        {:else}<button class="primary-button" onclick={() => editing = true}><NavIcon name="add" size={18} />Choose fragrances</button>{/if}
      </section>
    {/if}
  {/if}
</div>

<dialog bind:this={dialog} class="profile-dialog list-dialog" aria-labelledby="list-dialog-title" oncancel={event => { if (busy) event.preventDefault(); }}>
  <h2 id="list-dialog-title">{dialogAction === 'delete' ? 'Delete list?' : dialogAction === 'rename' ? 'Rename list' : 'Create list'}</h2>
  <form onsubmit={submit}>
    {#if dialogAction === 'delete'}
      <p>Delete “{selected}”? Its fragrances will stay on their shelves.</p>
    {:else}
      <label class="field">List name<input bind:this={nameInput} bind:value={draft} placeholder="e.g. Summer favourites" required disabled={busy} /></label>
    {/if}
    {#if dialogError}<div class="message error" role="alert">{dialogError}</div>{/if}
    <div class="list-actions">
      <button type="button" class="back-button" disabled={busy} onclick={() => dialog.close()}>Cancel</button>
      <button class={dialogAction === 'delete' ? 'back-button danger' : 'primary-button'} disabled={busy || (dialogAction !== 'delete' && !draft.trim())}>
        {busy ? 'Saving…' : dialogAction === 'create' ? 'Create list' : dialogAction === 'rename' ? 'Save name' : 'Delete list'}
      </button>
    </div>
  </form>
</dialog>

<style>
  .heading > div, .card-text { min-width: 0; }
  .heading h1, .card-text strong, .list-dialog p { overflow-wrap: anywhere; }
  .list-index, .member-list { list-style: none; margin: 0; padding: 0; }
  .list-index { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr)); gap: var(--space-lg); }
  .index-card { display: grid; width: 100%; height: 100%; overflow: hidden; padding: 0; text-align: start; color: var(--color-ink); }
  .index-card:hover, .index-card:focus-visible { border-color: var(--color-accent); }
  .cover { display: flex; justify-content: center; align-items: center; gap: var(--space-xs); height: 6.25rem; padding: var(--space-sm); background: var(--glass-stage); color: var(--color-accent); }
  .cover-image, .thumbnail { position: relative; display: grid; place-items: center; }
  .cover-image { min-width: 0; width: 30%; height: 100%; }
  .cover-image :global(img), .thumbnail :global(img) { width: 100%; height: 100%; object-fit: contain; min-height: 0; }
  .card-caption, .member-row { display: flex; align-items: center; justify-content: space-between; gap: var(--space-md); }
  .card-caption { padding: var(--space-md) var(--space-lg); }
  .card-text { display: grid; gap: 3px; }
  .card-text strong { font: 700 var(--text-lg)/1.25 var(--font-display); }
  .card-text small { color: var(--color-muted); font-size: var(--text-sm); overflow-wrap: anywhere; }
  .card-caption :global(svg), .member-row :global(svg) { flex-shrink: 0; }
  .list-toolbar, .list-actions { display: flex; align-items: center; flex-wrap: wrap; gap: var(--space-xs); }
  .list-toolbar { justify-content: space-between; }
  .list-actions { justify-content: flex-end; }
  .danger { color: var(--color-error); }
  .member-list { overflow: hidden; }
  .member-list li + li { border-top: 1px solid var(--color-rule); }
  .member-row { padding: var(--space-sm) var(--space-md); width: 100%; background: transparent; color: var(--color-ink); text-align: start; border: 0; cursor: pointer; }
  .member-row:hover, .member-row:focus-within { background: var(--glass-hover); }
  .member-row:focus-visible { outline-offset: -3px; }
  .member-row .card-text { flex: 1; }
  .member-row strong { font-size: var(--text-md); }
  .thumbnail { flex: none; width: 3rem; height: 3rem; padding: 4px; background: var(--glass-stage); border-radius: var(--radius-input); color: var(--color-accent); }
  .member-row input { width: 1.25rem; height: 1.25rem; accent-color: var(--color-accent); }
  .list-dialog { width: min(calc(100% - 2 * var(--space-md)), 28rem); color: var(--color-ink); }
  .list-dialog form { display: grid; gap: var(--space-md); }
  .list-dialog .field { margin: 0; }
  @media (max-width: 600px) {
    .list-index { gap: var(--space-sm); grid-template-columns: minmax(0, 1fr); }
    .index-card { grid-template-columns: minmax(5rem, 28%) minmax(0, 1fr); }
    .cover { height: auto; min-height: 5.25rem; }
    .cover-image { width: 100%; max-height: 4rem; }
    .cover-image ~ .cover-image { display: none; }
    .card-caption { padding: var(--space-sm) var(--space-md); }
  }
</style>
