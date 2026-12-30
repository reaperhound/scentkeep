<script lang="ts">
  import { onMount, tick, untrack } from 'svelte';
  import AsyncImage from '$lib/AsyncImage.svelte';
  import NavIcon from '$lib/NavIcon.svelte';
  import { backend, type CategorySuggestion, type NoteImage } from '$lib/backend';

  let { note, info, needsReview, onRename, onSaveCategories, onSetImage, onRemoveImage, onClose }: {
    note: string; info: NoteImage | undefined; needsReview: boolean;
    onRename: (note: string, name: string) => Promise<NoteImage>;
    onSaveCategories: (note: string, draft: string) => Promise<NoteImage>;
    onSetImage: (note: string, url: string) => Promise<NoteImage>;
    onRemoveImage: (note: string) => Promise<NoteImage>;
    onClose: (name: string, saved?: boolean) => void;
  } = $props();

  const id = $props.id();
  let savedName = $state(untrack(() => note));
  let savedCategories = $state(untrack(() => info?.categories.join(', ') ?? ''));
  let savedImage = $state(untrack(() => info?.imageUrl ?? ''));
  let name = $state(untrack(() => note));
  let categories = $state(untrack(() => info?.categories.join(', ') ?? ''));
  let imageLink = $state('');
  let removeImage = $state(false);
  let saving = $state(false);
  let error = $state('');
  let dialog: HTMLDialogElement;
  let title: HTMLHeadingElement;
  let errorMessage = $state<HTMLParagraphElement>();

  let categoryInput: HTMLInputElement;
  let categoryCaret = $state(0);
  let suggest = $state(false);
  let suggestions = $state<CategorySuggestion[]>([]);
  let highlighted = $state(-1);
  const expanded = $derived(suggest && suggestions.length > 0);
  const changed = $derived(name.trim() !== savedName || categories !== savedCategories ||
    (!!imageLink.trim() && imageLink.trim() !== savedImage) || removeImage);

  onMount(() => {
    dialog.showModal();
    title.focus();
  });

  $effect(() => {
    if (!suggest) return;
    const currentName = savedName;
    const draft = categories;
    const caret = categoryCaret;
    suggestions = [];
    highlighted = -1;
    let current = true;
    const timer = setTimeout(async () => {
      try {
        const matches = await backend.suggestNoteCategories(currentName, draft, caret);
        if (current) suggestions = matches;
      } catch {
        // Categories can still be entered manually.
      }
    }, 80);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });

  function trackCategory(input: HTMLInputElement, open = false) {
    const caret = input.selectionStart ?? input.value.length;
    if (open || caret !== categoryCaret) {
      categoryCaret = caret;
      suggest = true;
    }
  }

  async function selectCategory(suggestion: CategorySuggestion) {
    categories = suggestion.draft;
    categoryCaret = suggestion.caret;
    suggest = false;
    await tick();
    categoryInput.setSelectionRange(suggestion.caret, suggestion.caret);
  }

  function handleCategoryKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && expanded) {
      event.preventDefault();
      const count = suggestions.length;
      highlighted = event.key === 'ArrowDown'
        ? (highlighted + 1) % count
        : highlighted <= 0 ? count - 1 : highlighted - 1;
      document.getElementById(`${id}-option-${highlighted}`)?.scrollIntoView({ block: 'nearest' });
    } else if (event.key === 'ArrowDown' && !suggest) {
      event.preventDefault();
      suggest = true;
    } else if (event.key === 'Enter' && expanded && suggestions[highlighted]) {
      event.preventDefault();
      void selectCategory(suggestions[highlighted]);
    } else if (event.key === 'Escape' && expanded) {
      event.preventDefault();
      suggest = false;
    }
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (saving || !changed || !name.trim()) return;
    saving = true;
    suggest = false;
    error = '';
    let saved = false;
    let field = 'note name';
    try {
      if (name.trim() !== savedName) {
        const updated = await onRename(savedName, name.trim());
        savedName = name = updated.name;
        saved = true;
      }
      field = 'categories';
      if (categories !== savedCategories) {
        const updated = await onSaveCategories(savedName, categories);
        savedCategories = categories = updated.categories.join(', ');
        saved = true;
      }
      field = 'image';
      const link = imageLink.trim();
      if (removeImage || (link && link !== savedImage)) {
        const updated = removeImage ? await onRemoveImage(savedName) : await onSetImage(savedName, link);
        savedImage = updated.imageUrl;
      }
      onClose(savedName, true);
    } catch (cause) {
      const detail = cause instanceof Error ? cause.message : String(cause);
      error = `Couldn’t save the ${field}. ${detail}${saved ? ' Earlier changes were saved.' : ''}`;
      await tick();
      errorMessage?.focus();
    } finally {
      saving = false;
    }
  }
</script>

<dialog
  bind:this={dialog}
  class="profile-dialog note-editor"
  aria-labelledby={`${id}-title`}
  aria-describedby={`${id}-note`}
  oncancel={(event) => { event.preventDefault(); if (!saving) onClose(savedName); }}
>
  <form class="editor-form" onsubmit={save} aria-busy={saving}>
    <header class="editor-header">
      <div class="image-preview">
        {#if savedImage && !removeImage}
          <AsyncImage src={savedImage} alt="Current note image" fallback="notes" />
        {:else}
          <NavIcon name="notes" size={24} />
        {/if}
      </div>
      <div class="editor-heading">
        <h2 id={`${id}-title`} tabindex="-1" bind:this={title}>Edit perfume note</h2>
        <p id={`${id}-note`} title={savedName}>{savedName}</p>
      </div>
      <button type="button" class="close-editor" aria-label="Close editor" disabled={saving} onclick={() => onClose(savedName)}>
        <NavIcon name="close" size={20} />
      </button>
    </header>

    <div class="editor-body">
      {#if error}<p class="message error" role="alert" tabindex="-1" bind:this={errorMessage}>{error}</p>{/if}
      <div class="editor-field">
        <label for={`${id}-name`}>Note name</label>
        <input class="text-input" id={`${id}-name`} bind:value={name} required disabled={saving} />
      </div>

      <div class="editor-field">
        <label for={`${id}-categories`}>Categories</label>
        <div class="category-control">
          <input
            class="text-input" id={`${id}-categories`} role="combobox" aria-autocomplete="list"
            aria-expanded={expanded} aria-controls={expanded ? `${id}-suggestions` : undefined}
            aria-activedescendant={expanded && highlighted >= 0 ? `${id}-option-${highlighted}` : undefined}
            aria-describedby={`${id}-category-hint`} autocomplete="off" placeholder="Citrus, Woody"
            bind:this={categoryInput} bind:value={categories} disabled={saving}
            onfocus={(event) => trackCategory(event.currentTarget, true)}
            oninput={(event) => trackCategory(event.currentTarget, true)}
            onclick={(event) => trackCategory(event.currentTarget, true)}
            onselect={(event) => trackCategory(event.currentTarget)}
            onkeyup={(event) => trackCategory(event.currentTarget)}
            onblur={() => suggest = false} onkeydown={handleCategoryKeydown}
          />
          {#if expanded}
            <div class="note-suggestions" id={`${id}-suggestions`} role="listbox" aria-label="Category suggestions">
              {#each suggestions as suggestion, index (suggestion.label)}
                <button type="button" role="option" tabindex="-1" id={`${id}-option-${index}`}
                  aria-selected={highlighted === index} class:highlighted={highlighted === index}
                  onpointerdown={(event) => event.preventDefault()} onclick={() => selectCategory(suggestion)}>
                  {suggestion.label}
                </button>
              {/each}
            </div>
          {/if}
        </div>
        <p class="field-hint" id={`${id}-category-hint`}>
          {needsReview ? 'Separate standard categories with commas.' : 'Separate categories with commas.'}
        </p>
      </div>

      <div class="editor-field editor-image">
        <label for={`${id}-image`}>Image link</label>
        <input class="text-input" id={`${id}-image`} type="url" autocomplete="off" inputmode="url"
          placeholder="https://example.com/note.jpg" aria-describedby={`${id}-image-hint`}
          bind:value={imageLink} disabled={saving} oninput={() => removeImage = false} />
        <p class="field-hint" id={`${id}-image-hint`}>
          {#if removeImage}The current image will be removed when you save.
          {:else if savedImage}Paste a link to replace the current image.
          {:else}Use a direct image link, for example from Parfumo.{/if}
        </p>
        {#if savedImage}
          <button type="button" class="image-action" disabled={saving} onclick={() => {
            removeImage = !removeImage;
            if (removeImage) imageLink = '';
          }}>{removeImage ? 'Keep current image' : 'Remove current image'}</button>
        {/if}
      </div>
    </div>

    <footer class="editor-footer">
      <button class="back-button" type="button" disabled={saving} onclick={() => onClose(savedName)}>Cancel</button>
      <button class="primary-button" type="submit" disabled={saving || !name.trim() || !changed}>
        {saving ? 'Saving…' : 'Save changes'}
      </button>
    </footer>
  </form>
</dialog>

<style>
  .profile-dialog.note-editor {
    width: min(calc(100% - 2 * var(--space-md)), 34rem);
    padding: 0;
    max-height: calc(100dvh - var(--safe-top) - var(--safe-bottom) - 2 * var(--space-md));
    overflow: hidden;
    background: var(--glass-sheen), var(--color-card);
  }

  .editor-form {
    display: flex;
    flex-direction: column;
    max-height: inherit;
    --editor-inset: var(--space-lg);
  }

  .editor-header, .editor-body, .editor-footer { padding-inline: var(--editor-inset); }
  .editor-header {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-sm);
    padding-block: var(--space-md);
    border-bottom: 1px solid var(--glass-line);
  }

  .image-preview {
    position: relative;
    display: grid;
    place-items: center;
    inline-size: 52px;
    block-size: 52px;
    overflow: hidden;
    border-radius: var(--radius-input);
    background: var(--glass-stage);
    color: var(--color-accent);
  }
  .image-preview :global(img) { width: 100%; height: 100%; object-fit: contain; }

  .editor-heading h2 { margin: 0; font-size: 1.375rem; line-height: 1.2; }
  .editor-heading h2:focus { outline: none; }
  .editor-heading p {
    margin: var(--space-2xs) 0 0;
    overflow: hidden;
    color: var(--color-ink-2);
    font-size: var(--text-sm);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .close-editor {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--color-ink-2);
  }
  .close-editor:hover:enabled { background: var(--glass-hover); }

  .editor-body {
    display: grid;
    gap: var(--space-lg);
    min-height: 0;
    padding-block: var(--space-lg);
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .editor-body .message { margin: 0; }
  .editor-field { display: grid; gap: 6px; min-width: 0; }
  .editor-field label { font-weight: 650; }
  .editor-field input { width: 100%; min-height: 44px; }
  .field-hint { margin: 0; font-size: var(--text-sm); color: var(--color-ink-2); }
  .editor-image { padding-top: var(--space-md); border-top: 1px solid var(--glass-line); }
  .image-action {
    justify-self: start;
    min-height: 44px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-input);
    background: transparent;
    color: var(--color-ink-2);
    font-size: var(--text-sm);
    font-weight: 650;
    text-decoration: underline;
    text-underline-offset: .2em;
  }
  .image-action:hover:enabled { color: var(--color-ink); }

  .category-control { position: relative; }
  .category-control .note-suggestions { max-height: 8.5rem; }
  .category-control .note-suggestions button { min-height: 44px; overflow-wrap: anywhere; }

  .editor-footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-xs);
    padding-block: var(--space-md);
    border-top: 1px solid var(--glass-line);
  }
  .editor-footer button { min-height: 44px; }

  @media (max-width: 480px) {
    .editor-form { --editor-inset: var(--space-md); }
    .editor-header { gap: var(--space-xs); }
    .editor-heading h2 { font-size: 1.125rem; }
    .image-preview { inline-size: 40px; block-size: 40px; }
    .editor-body { gap: var(--space-md); padding-block: var(--space-md); }
  }
</style>
