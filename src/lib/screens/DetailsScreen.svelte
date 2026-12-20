<script lang="ts">
  import AsyncImage from '$lib/AsyncImage.svelte';
  import type { AccordBar, Fragrance, NoteImage } from '$lib/backend';
  import AccordBars from '$lib/AccordBars.svelte';
  import FragrancePriority from '$lib/FragrancePriority.svelte';
  import NavIcon from '$lib/NavIcon.svelte';
  import './fragrance-detail.css';

  let { fragrance, noteImages, accords, accordsLoading, accordsError, backLabel = 'Back to collection', onBack, onEdit, onChangePriority, onCopyImage }: {
    fragrance: Fragrance;
    noteImages: NoteImage[];
    accords: AccordBar[];
    accordsLoading: boolean;
    accordsError: string;
    backLabel?: string;
    onBack: () => void;
    onEdit: () => void;
    onChangePriority: (id: number, priority?: number) => Promise<string | null>;
    onCopyImage?: (id: number) => void;
  } = $props();

  const ratingFields = [{ key: 'scent', label: 'Scent' }, { key: 'longevity', label: 'Longevity' }, { key: 'sillage', label: 'Sillage' }, { key: 'bottle', label: 'Bottle' }, { key: 'valueForMoney', label: 'Value for money' }] as const;
  const imagesByName = $derived(new Map(noteImages.map((note) => [note.name.toLocaleLowerCase(), note.imageUrl])));
  function handleKeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || event.isComposing || event.repeat || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    if (event.key !== 'Escape' && event.key !== 'Backspace') return;
    if (event.target instanceof HTMLElement && event.target.closest('input, textarea, select, [contenteditable]:not([contenteditable="false"]), [role="dialog"]')) return;
    event.preventDefault();
    onBack();
  }
  function thumbnail(imageUrl: string, width = 96) {
    if (!imageUrl.startsWith('https://media.parfumo.com/notes_png/')) return imageUrl;
    const url = new URL(imageUrl);
    url.searchParams.set('width', String(width));
    url.searchParams.delete('aspect_ratio');
    return url.toString();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<article class="page-content fragrance-detail" aria-labelledby="fragrance-name">
  <div class="fragrance-sheet">
    <div class="fragrance-actions">
      <button type="button" class="detail-back" title={`${backLabel} (Esc or Backspace)`} aria-keyshortcuts="Escape Backspace" onclick={onBack}>
        <NavIcon name="back" size={18} />{backLabel}
      </button>
      {#if onCopyImage && fragrance.imageUrl && fragrance.id !== undefined}
        {@const id = fragrance.id}
        <button type="button" class="detail-edit" onclick={() => onCopyImage(id)}>Copy image</button>
      {/if}
      <button type="button" class="detail-edit" onclick={onEdit}>
        <NavIcon name="edit" size={18} />Edit fragrance
      </button>
    </div>

    <div class="fragrance-overview">
      <section class="fragrance-identity fragrance-glass" aria-labelledby="fragrance-name">
        <div class="fragrance-bottle" data-copy-fragrance={onCopyImage && fragrance.imageUrl ? fragrance.id : undefined}>
          {#if fragrance.imageUrl}
            <AsyncImage src={fragrance.imageUrl} alt={`${fragrance.name} bottle`} />
          {:else}
            <div class="detail-placeholder"><NavIcon name="bottle" size={64} /><small>No bottle image</small></div>
          {/if}
        </div>
        <h1 id="fragrance-name">{fragrance.name}</h1>
        <p class="fragrance-byline"><span>{fragrance.brand}</span> <span>{fragrance.year}</span></p>
        {#if fragrance.collection}<p class="fragrance-line">{fragrance.collection}</p>{/if}
        <div class="fragrance-tags">
          {#if fragrance.audience}<span>{fragrance.audience}</span>{/if}
          {#if fragrance.concentration}<span>{fragrance.concentration}</span>{/if}
        </div>
        <div class="fragrance-shelf">
          <strong>{fragrance.shelf}</strong>
          <div class="fragrance-facts">
            <span>Owned: {fragrance.bottlesOwned}</span>
            <span>Finished: {fragrance.bottlesFinished}</span>
            {#if fragrance.favourite}<span class="favourite-label"><NavIcon name="star" size={16} />Favourite</span>{/if}
            {#if fragrance.priceBought != null}<span>Price bought: {fragrance.priceBought.toFixed(2)}</span>{/if}
            {#if fragrance.shelf === 'Wishlist' && fragrance.currentPrice != null}<span>Current price: {fragrance.currentPrice.toFixed(2)}</span>{/if}
          </div>
        </div>
      </section>

      <AccordBars {accords} loading={accordsLoading} error={accordsError} />
    </div>

    {#if fragrance.id !== undefined}
      <section class="fragrance-glass priority-card" aria-labelledby="fragrance-priority">
        <div>
          <h2 id="fragrance-priority">Priority level</h2>
          <p>Tap Priority for each recommendation, or set the level yourself.</p>
        </div>
        <FragrancePriority {fragrance} manual onChange={onChangePriority} />
      </section>
    {/if}

    <section aria-labelledby="fragrance-pyramid">
      <h2 id="fragrance-pyramid">Fragrance pyramid</h2>
      <div class="fragrance-stages">
        {#each [{ title: 'Top notes', notes: fragrance.topNotes }, { title: 'Heart notes', notes: fragrance.heartNotes }, { title: 'Base notes', notes: fragrance.baseNotes }] as group}
          <section class="fragrance-stage fragrance-glass">
            <h3>{group.title}</h3>
            {#if group.notes.length}
              <ul class="fragrance-notes">
                {#each group.notes as note}
                  {@const image = imagesByName.get(note.toLocaleLowerCase())}
                  <li>
                    <div class="fragrance-note-image">
                      {#if image}<AsyncImage src={thumbnail(image)} fallback="notes" alt="" loading="lazy" />
                      {:else}<NavIcon name="notes" size={22} />{/if}
                    </div>
                    <span>{note}</span>
                  </li>
                {/each}
              </ul>
            {:else}
              <p class="no-notes">No notes recorded</p>
            {/if}
          </section>
        {/each}
      </div>
    </section>

    <div class="fragrance-metadata">
      <section class="fragrance-glass">
        <div class="fragrance-meta-line"><h2>Perfumer</h2><p>{fragrance.perfumer || 'Not recorded'}</p></div>
      </section>
      <section class="fragrance-glass">
        <div class="fragrance-meta-line">
          <h2>Overall rating</h2>
          {#if fragrance.bottleRating != null}
            <p><strong>{fragrance.bottleRating.toFixed(1)}</strong> / 10</p>
          {:else}<p>Not rated yet</p>{/if}
        </div>
        {#if fragrance.bottleRating != null}
          <div class="rating-bar" aria-hidden="true"><div style:width={`${fragrance.bottleRating * 10}%`}></div></div>
          {#if fragrance.ratings && ratingFields.some(({ key }) => fragrance.ratings[key] != null)}
            <div class="fragrance-facts">
              {#each ratingFields as { key, label }}
                {#if fragrance.ratings[key] != null}<small>{label}: {fragrance.ratings[key]?.toFixed(1)} / 10</small>{/if}
              {/each}
            </div>
          {/if}
        {/if}
      </section>
    </div>
    {#if fragrance.description}<p class="fragrance-description fragrance-glass">{fragrance.description}</p>{/if}
  </div>
</article>

<style>
  .priority-card {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-sm);
    padding: var(--space-md);
  }
  .priority-card p {
    margin-top: var(--space-2xs);
    color: var(--color-ink-2);
    font-size: var(--text-sm);
  }
</style>
