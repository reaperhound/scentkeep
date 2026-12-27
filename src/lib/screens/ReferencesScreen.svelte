<script lang="ts">
  import ListingSortMenu from '$lib/ListingSortMenu.svelte';
  import { compareByDate, type ListingSort } from '$lib/date-sort';
  import { onMount, tick } from 'svelte';
  import { isTauri } from '@tauri-apps/api/core';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import NavIcon from '$lib/NavIcon.svelte';
  import SelectMenu from '$lib/SelectMenu.svelte';
  import ReferenceTagsInput from './ReferenceTagsInput.svelte';
  import { makeThumbnail, parseTags, references, webUrl, type Reference } from '$lib/references';

  const blank = () => ({ title: '', url: '', note: '', imageUrl: '', uploadedImage: '', tags: '' });
  const normalize = (value: string) => value.toLowerCase();
  const id = $props.id();
  let entries = $state<Reference[]>([]);
  let search = $state('');
  let sort = $state<ListingSort>('last-created');
  let selectedTag = $state('');
  let loading = $state(true);
  let loadError = $state('');
  let linkError = $state('');
  let feedback = $state('');
  let editor: HTMLDialogElement;
  let titleInput = $state<HTMLInputElement>();
  let addButton: HTMLButtonElement;
  let cancelDeleteButton = $state<HTMLButtonElement>();
  let draft = $state(blank());
  let editingId = $state<number | null>(null);
  let confirmDelete = $state(false);
  let busy = $state(false);
  let preparingImage = $state(false);
  let formError = $state('');
  let imageError = $state('');

  let availableTags = $derived(parseTags(entries.flatMap((entry) => entry.tags).join(',')).sort((a, b) => a.localeCompare(b)));
  let visible = $derived(entries.filter((entry) => {
    if (selectedTag && !entry.tags.some((tag) => normalize(tag) === selectedTag)) return false;
    const text = normalize([entry.title, entry.url, entry.note, ...entry.tags].join(' '));
    return search.trim().toLowerCase().split(/\s+/).every((term) => text.includes(term));
  }).sort((a, b) => compareByDate(a, b, sort)));
  let preview = $derived(draft.uploadedImage || webUrl(draft.imageUrl)?.href || '');

  onMount(() => { void load(); });

  async function load() {
    loading = true;
    loadError = '';
    try {
      entries = await references.list();
    } catch (error) {
      loadError = String(error);
    } finally {
      loading = false;
    }
  }

  async function openEditor(entry?: Reference) {
    editingId = entry?.id ?? null;
    draft = entry ? {
      title: entry.title,
      url: entry.url,
      note: entry.note,
      imageUrl: entry.thumbnail.startsWith('data:') ? '' : entry.thumbnail,
      uploadedImage: entry.thumbnail.startsWith('data:') ? entry.thumbnail : '',
      tags: entry.tags.join(', ')
    } : blank();
    confirmDelete = false;
    formError = '';
    imageError = '';
    feedback = '';
    linkError = '';
    await tick();
    editor.showModal();
    titleInput?.focus({ preventScroll: true });
  }

  async function pickImage(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    preparingImage = true;
    imageError = '';
    try {
      draft.uploadedImage = await makeThumbnail(file);
      draft.imageUrl = '';
    } catch {
      imageError = 'Could not read that image. Choose another file or paste an image URL.';
    } finally {
      preparingImage = false;
    }
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy || preparingImage) return;
    formError = '';
    const title = draft.title.trim();
    const url = webUrl(draft.url);
    const imageUrl = webUrl(draft.imageUrl);
    if (!title || !url || (draft.imageUrl.trim() && !imageUrl)) {
      formError = !title ? 'Enter a title.' : !url ? 'Enter a web link starting with https:// or http://.' : 'Enter an image URL starting with https:// or http://.';
      return;
    }
    busy = true;
    try {
      const entry = await references.save(editingId, {
        title,
        url: url.href,
        note: draft.note.trim(),
        thumbnail: draft.uploadedImage || imageUrl?.href || '',
        tags: parseTags(draft.tags)
      });
      entries = editingId === null ? [entry, ...entries] : entries.map((item) => item.id === entry.id ? entry : item);
      if (!visible.some((item) => item.id === entry.id)) clearFilters();
      feedback = editingId === null ? 'Reference added.' : 'Reference updated.';
      editor.close();
    } catch (error) {
      formError = `Could not save the reference. ${String(error)}`;
    } finally {
      busy = false;
    }
  }

  async function askToDelete() {
    confirmDelete = true;
    formError = '';
    await tick();
    cancelDeleteButton?.focus();
  }

  async function cancelDelete() {
    confirmDelete = false;
    formError = '';
    await tick();
    titleInput?.focus();
  }

  async function remove() {
    const id = editingId;
    if (id === null || busy) return;
    busy = true;
    formError = '';
    try {
      await references.delete(id);
      entries = entries.filter((entry) => entry.id !== id);
      if (!availableTags.some((tag) => normalize(tag) === selectedTag)) selectedTag = '';
      feedback = 'Reference deleted.';
      editor.close();
      addButton.focus();
    } catch (error) {
      formError = `Could not delete the reference. ${String(error)}`;
    } finally {
      busy = false;
    }
  }

  function clearFilters() {
    search = '';
    selectedTag = '';
  }

  async function follow(event: MouseEvent, url: URL) {
    if (!isTauri()) return;
    event.preventDefault();
    linkError = '';
    try {
      await openUrl(url.href);
    } catch (error) {
      linkError = `Could not open the link. ${String(error)}`;
    }
  }
</script>

<div class="page-content">
  <div class="heading">
    <div>
      <h1>References</h1>
      <p>Keep the shops, price sheets, and groups you buy from in one place.</p>
    </div>
    <button type="button" class="primary-button" bind:this={addButton} disabled={loading || !!loadError} onclick={() => openEditor()}>
      <NavIcon name="add" size={18} /> Add reference
    </button>
  </div>

  <div class="visually-hidden" role="status">{feedback}</div>
  {#if linkError}<div class="message error" role="alert">{linkError}</div>{/if}
  {#if loading}
    <p role="status">Loading references…</p>
  {:else if loadError}
    <div class="message error" role="alert">Could not load references. {loadError}</div>
    <button type="button" class="back-button" onclick={load}>Try again</button>
  {:else if entries.length === 0}
    <div class="empty-state">
      <div class="empty-icon"><NavIcon name="link" size={42} /></div>
      <h2>No references yet</h2>
      <p>Save your first source and add a note to remember what you buy there.</p>
    </div>
  {:else}
    <div class="library-toolbar reference-toolbar">
      <label class="search-box">
        <NavIcon name="search" size={18} />
        <input type="search" aria-label="Search references" placeholder="Search references…" bind:value={search} />
      </label>
      {#if availableTags.length}
        <div class="tag-filter">
          <NavIcon name="tag" size={16} />
          <SelectMenu label="Filter by tag" bind:value={selectedTag} options={[
            { value: '', label: 'All tags' },
            ...availableTags.map((tag) => ({ value: normalize(tag), label: tag }))
          ]} />
        </div>
      {/if}
      <ListingSortMenu label="Sort references" bind:value={sort} />
      <span class="result-count" role="status">{visible.length} {visible.length === 1 ? 'reference' : 'references'}</span>
    </div>

    {#if visible.length === 0}
      <div class="empty-state">
        <div class="empty-icon"><NavIcon name="search" size={36} /></div>
        <h2>No matching references</h2>
        <p>Try a different search or clear your filters.</p>
        <button type="button" class="back-button" onclick={clearFilters}>Clear filters</button>
      </div>
    {:else}
      <ul class="reference-list glass-panel" aria-label="Saved references">
        {#each visible as entry (entry.id)}
          {@const destination = webUrl(entry.url)}
          <li class="reference-row">
            <div class="reference-thumbnail" aria-hidden="true">
              {#if entry.thumbnail}
                <AsyncImage src={entry.thumbnail} fallback="link" loading="lazy" />
              {:else}
                <NavIcon name="link" size={28} />
              {/if}
            </div>
            <div class="reference-info">
              <h2>
                {#if destination}
                  <a href={destination.href} target="_blank" rel="noreferrer" onclick={(event) => follow(event, destination)}>
                    {entry.title} <NavIcon name="external" size={16} />
                  </a>
                {:else}
                  {entry.title}
                {/if}
              </h2>
              {#if destination}<p class="reference-domain">{destination.hostname}</p>{/if}
              {#if entry.note}<p class="reference-note">{entry.note}</p>{/if}
              {#if entry.tags.length}
                <div class="reference-tags" aria-label="Tags">
                  {#each entry.tags as tag (tag)}
                    <button type="button" class="tag-chip" aria-pressed={selectedTag === normalize(tag)} onclick={() => selectedTag = selectedTag === normalize(tag) ? '' : normalize(tag)}>{tag}</button>
                  {/each}
                </div>
              {/if}
            </div>
            <button type="button" class="back-button reference-edit" aria-label={`Edit ${entry.title}`} title={`Edit ${entry.title}`} onclick={() => openEditor(entry)}>
              <NavIcon name="edit" size={17} />
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</div>

<dialog class="profile-dialog reference-dialog" aria-labelledby={`${id}-title`} bind:this={editor}
  oncancel={(event) => { if (busy || preparingImage) event.preventDefault(); }}>
  {#if confirmDelete}
    <h2 id={`${id}-title`}>Delete reference?</h2>
    <p class="delete-copy">“{entries.find((entry) => entry.id === editingId)?.title}” will be removed from References.</p>
    {#if formError}<p class="message error" role="alert">{formError}</p>{/if}
    <div class="reference-actions">
      <button class="back-button" type="button" bind:this={cancelDeleteButton} disabled={busy} onclick={cancelDelete}>Cancel</button>
      <button class="back-button delete-reference" type="button" disabled={busy} onclick={remove}>{busy ? 'Deleting…' : 'Delete reference'}</button>
    </div>
  {:else}
    <h2 id={`${id}-title`}>{editingId === null ? 'Add reference' : 'Edit reference'}</h2>
    <form onsubmit={save} aria-busy={busy || preparingImage}>
      <fieldset disabled={busy || preparingImage}>
        <label class="field">Title<input required maxlength="200" bind:this={titleInput} bind:value={draft.title} placeholder="e.g. Decant price list" /></label>
        <label class="field">Link<input required type="url" inputmode="url" bind:value={draft.url} placeholder="https://" /></label>
        <label class="field">Note<textarea rows="3" bind:value={draft.note} placeholder="What do you buy here?"></textarea></label>
        <ReferenceTagsInput bind:value={draft.tags} tags={availableTags} />
        <div class="thumbnail-editor">
          {#if preview}
            <div class="reference-thumbnail" aria-hidden="true"><AsyncImage src={preview} fallback="link" /></div>
          {/if}
          <div class="thumbnail-fields">
            <label class="field">Thumbnail URL<input type="url" inputmode="url" value={draft.imageUrl} placeholder="https://" oninput={(event) => { draft.imageUrl = event.currentTarget.value; draft.uploadedImage = ''; imageError = ''; }} /></label>
            <div class="thumbnail-actions">
              <label class="upload-label back-button">
                {draft.uploadedImage ? 'Replace image' : 'Upload image'}
                <input type="file" class="visually-hidden" accept="image/*" aria-label={draft.uploadedImage ? 'Replace image' : 'Upload image'} onchange={pickImage} />
              </label>
              {#if draft.imageUrl || draft.uploadedImage}
                <button type="button" class="back-button" onclick={() => { draft.imageUrl = ''; draft.uploadedImage = ''; imageError = ''; }}>Remove image</button>
              {/if}
            </div>
          </div>
        </div>
        {#if imageError}<p class="message error" role="alert">{imageError}</p>{/if}
      </fieldset>
      {#if preparingImage}<p class="image-progress" role="status">Preparing thumbnail…</p>{/if}
      {#if formError}<p class="message error" role="alert">{formError}</p>{/if}
      <div class="reference-actions">
        {#if editingId !== null}
          <button type="button" class="back-button delete-reference" disabled={busy || preparingImage} onclick={askToDelete}><NavIcon name="trash" size={17} /> Delete</button>
        {/if}
        <button type="button" class="back-button cancel-editor" disabled={busy || preparingImage} onclick={() => editor.close()}>Cancel</button>
        <button type="submit" class="primary-button" disabled={busy || preparingImage}>{busy ? 'Saving…' : 'Save reference'}</button>
      </div>
    </form>
  {/if}
</dialog>

<style>
  .reference-toolbar { flex-wrap: wrap; justify-content: flex-start; }
  .reference-toolbar .search-box { flex: 1 1 15rem; max-width: 28rem; }
  .tag-filter { display: flex; align-items: center; gap: var(--space-xs); max-width: 100%; }
  .tag-filter :global(svg) { flex: none; }
  .result-count { margin-inline-start: auto; }
  .reference-list { list-style: none; margin: 0; padding: 0 var(--space-lg); }
  .reference-row {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--space-md);
    padding: var(--space-md) 0;
  }
  .reference-row + .reference-row { border-top: 1px solid var(--color-rule); }
  .reference-thumbnail {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    width: 68px;
    aspect-ratio: 1;
    overflow: hidden;
    border-radius: var(--radius-input);
    color: var(--color-accent);
    background: var(--glass-stage);
  }
  .reference-thumbnail :global(img) { position: absolute; width: 100%; height: 100%; object-fit: cover; }
  .reference-info { overflow-wrap: anywhere; }
  .reference-info h2 { max-inline-size: none; margin: 0; font: 720 1.125rem/1.3 var(--font-display); }
  .reference-info h2 a { color: var(--color-ink); text-decoration: none; }
  .reference-info h2 a:hover { text-decoration: underline; text-underline-offset: .18em; }
  .reference-info h2 :global(svg) { display: inline-block; vertical-align: -.13em; color: var(--color-accent); }
  .reference-domain { margin: var(--space-2xs) 0 0; color: var(--color-muted); font-size: var(--text-sm); }
  .reference-note { margin: var(--space-xs) 0 0; max-width: 70ch; white-space: pre-wrap; }
  .reference-tags { display: flex; flex-wrap: wrap; gap: var(--space-2xs); margin-top: var(--space-xs); }
  .tag-chip {
    max-width: 100%;
    min-height: 32px;
    padding: var(--space-2xs) var(--space-sm);
    border: 1px solid var(--color-rule);
    border-radius: var(--radius-pill);
    background: var(--color-paper-2);
    color: var(--color-ink);
    font-size: var(--text-xs);
    overflow-wrap: anywhere;
  }
  .tag-chip:hover, .tag-chip[aria-pressed='true'] { border-color: var(--color-accent); }
  .tag-chip[aria-pressed='true'] { font-weight: 700; background: var(--color-card); }
  .reference-edit { min-width: 44px; padding: 0; }
  .reference-dialog { width: min(calc(100% - 2 * var(--space-md)), 560px); color: var(--color-ink); }
  .reference-dialog fieldset { display: grid; gap: var(--space-sm); min-width: 0; margin: 0; padding: 0; border: 0; }
  .reference-dialog .field { margin: 0; }
  .reference-dialog textarea { min-height: 5rem; }
  .reference-dialog .message { margin: var(--space-sm) 0 0; overflow-wrap: anywhere; }
  .thumbnail-editor { display: flex; align-items: start; gap: var(--space-sm); }
  .thumbnail-fields { flex: 1; min-width: 0; }
  .thumbnail-actions, .reference-actions { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-xs); }
  .thumbnail-actions { margin-top: var(--space-xs); }
  .reference-actions { justify-content: flex-end; margin-top: var(--space-lg); }
  .reference-actions .cancel-editor { margin-inline-start: auto; }
  .delete-reference { color: var(--color-error); }
  .delete-copy { overflow-wrap: anywhere; }
  .upload-label { position: relative; cursor: pointer; }
  .upload-label:focus-within { outline: 2px solid var(--color-focus); outline-offset: 2px; }
  .image-progress { color: var(--color-muted); }

  @media (max-width: 36rem) {
    .reference-list { padding-inline: var(--space-sm); }
    .reference-row { gap: var(--space-xs); }
    .reference-thumbnail { width: 48px; }
    .reference-edit { min-width: 40px; }
    .reference-toolbar { flex-direction: row; align-items: center; gap: var(--space-xs); }
    .reference-toolbar .search-box { flex-basis: 100%; max-width: none; }
    .reference-actions > button, .thumbnail-actions > :is(button, label) { padding-inline: var(--space-sm); }
    .reference-actions .delete-reference :global(svg) { display: none; }
  }
</style>
