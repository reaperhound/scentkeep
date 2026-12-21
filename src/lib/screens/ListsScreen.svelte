<script lang="ts">
  import { onMount } from 'svelte';
  import { backend, type CustomList, type Fragrance, type ListEdit } from '$lib/backend';

  let { entries, selected = $bindable(''), onOpen }: { entries: Fragrance[], selected: string, onOpen: (entry: Fragrance) => void } = $props();
  let lists = $state<CustomList[]>([]);
  let current = $derived(lists.find(list => list.name === selected));
  let name = $state('');
  let newName = $state('');
  let editing = $state(false);
  let deleting = $state(false);
  let busy = $state(true);
  let error = $state('');
  let memberKeys = $derived(new Set(current?.members.map(pair => JSON.stringify(pair))));
  const contains = (entry: Fragrance) => memberKeys.has(JSON.stringify([entry.name, entry.brand]));

  onMount(async () => {
    try {
      lists = await backend.customLists();
      if (!lists.some(list => list.name === selected)) selected = lists[0]?.name ?? '';
    } catch (e) { error = String(e); }
    finally { busy = false; }
  });

  async function save(list: string, edit: ListEdit) {
    busy = true;
    error = '';
    try {
      lists = await backend.editList(list, edit);
      if (edit.action === 'create') { selected = list.trim(); name = ''; editing = true; }
      if (edit.action === 'rename') selected = edit.name.trim();
      if (edit.action === 'delete') { selected = lists[0]?.name ?? ''; editing = false; }
      deleting = false;
      newName = selected;
    } catch (e) { error = String(e); }
    finally { busy = false; }
  }
</script>

<section class="lists">
  <h1>Custom lists</h1>
  {#if error}<p role="alert">{error}</p>{/if}
  <form onsubmit={(event) => { event.preventDefault(); void save(name, { action: 'create' }); }}>
    <input aria-label="New list name" placeholder="New list name" required bind:value={name} />
    <button class="primary-button" disabled={busy || !name.trim()}>Create list</button>
  </form>
  {#if lists.length}
    <label>List <select bind:value={selected} disabled={busy} onchange={() => { editing = false; deleting = false; }}>
      {#each lists as list}<option value={list.name}>{list.name} ({list.members.length})</option>{/each}
    </select></label>
  {/if}
  {#if current}
    <div class="list-heading"><h2>{current.name}</h2><button class="back-button" disabled={busy} onclick={() => { editing = !editing; deleting = false; newName = selected; }}>{editing ? 'Done' : 'Edit list'}</button></div>
    {#if editing}
      <form onsubmit={(event) => { event.preventDefault(); void save(selected, {action: 'rename', name: newName}); }}>
        <input aria-label="List name" bind:value={newName} required />
        <button class="back-button" disabled={busy || !newName.trim() || newName.trim() === selected}>Rename</button>
        <button class="back-button" type="button" disabled={busy} onclick={() => deleting = true}>Delete list</button>
      </form>
      {#if deleting}
        <div class="list-heading">Delete “{selected}”? Your fragrances will stay on their shelves.
          <button class="back-button" disabled={busy} onclick={() => save(selected, {action:'delete'})}>Delete</button>
          <button class="back-button" onclick={() => deleting = false}>Cancel</button>
        </div>
      {/if}
      <fieldset disabled={busy}><legend>Fragrances in this list</legend>
        {#each entries as entry (entry.id)}
          <label class="member"><input type="checkbox" checked={contains(entry)} onchange={(event) => save(selected, {action:'member', id:entry.id!, included:event.currentTarget.checked})} /> {entry.name} · {entry.brand}</label>
        {:else}<p>Add a fragrance to your collection first.</p>{/each}
      </fieldset>
    {:else}
      {#each entries.filter(contains) as entry (entry.id)}
        <button class="back-button member" onclick={() => onOpen(entry)}>{entry.name} · {entry.brand}</button>
      {:else}<p>This list is empty. Choose Edit list to add fragrances.</p>{/each}
    {/if}
  {/if}
</section>

<style>
  .lists { display: grid; gap: 1rem; max-width: 56rem; margin: auto; padding: clamp(1rem, 4vw, 3rem); }
  form, .list-heading { display: flex; flex-wrap: wrap; align-items: center; gap: .65rem; }
  input:not([type=checkbox]), select { padding: .65rem; font: inherit; max-width: 100%; }
  .member { display: flex; gap: .6rem; align-items: center; padding: .55rem; }
  fieldset { border: 0; padding: 0; min-width: 0; }
  h2 { overflow-wrap: anywhere; }
</style>
