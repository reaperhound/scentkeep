<script lang="ts">
  import type { AccordBar } from '$lib/backend';
  import './accord-bars.css';

  // Keep category assignments stable while the palette supplies their colors.
  const colors = Array.from({ length: 7 }, (_, index) => `var(--color-accord-${index + 1})`);
  function categoryColor(key: string) {
    if (/citrus/.test(key)) return 0;
    if (/wood|moss/.test(key)) return 2;
    if (/balsam/.test(key)) return 6;
    if (/herb|green|spic/.test(key)) return 1;
    if (/orient/.test(key)) return 5;
    if (/resin/.test(key)) return 2;
    if (/incense/.test(key)) return 3;
    if (/musk|amber|animal/.test(key)) return 3;
    if (/flor|violet/.test(key)) return 2;
    if (/aquatic|marine|fresh/.test(key)) return 4;
    if (/textile|cotton/.test(key)) return 6;
    return [...key].reduce((hash, char) => (hash * 31 + char.charCodeAt(0)) >>> 0, 0) % colors.length;
  }

  let {
    accords,
    loading = false,
    error = ''
  }: { accords: AccordBar[]; loading?: boolean; error?: string } = $props();
  let accordColors = $derived.by(() => {
    const used = new Set<number>();
    return accords.map((accord) => {
      let index = categoryColor(accord.key.toLowerCase());
      while (used.has(index) && used.size < colors.length) index = (index + 1) % colors.length;
      used.add(index);
      return colors[index];
    });
  });
</script>

<section class="accord-palette fragrance-glass" aria-labelledby="main-accords-title">
  <header class="palette-heading">
    <div>
      <h2 id="main-accords-title">Main accords</h2>
      <p id="main-accords-description" title="Estimated from the categories assigned to each note">Relative strength</p>
    </div>
    {#if !loading && !error && accords.length}
      <span class="palette-count">{accords.length} {accords.length === 1 ? 'accord' : 'accords'}</span>
    {/if}
  </header>

  {#if loading}
    <div class="palette-state" role="status">
      <span>Calculating accords…</span>
      <div class="palette-skeleton" aria-hidden="true"><i></i><i></i><i></i></div>
    </div>
  {:else if error}
    <p class="palette-state accord-state-error" role="alert">Could not calculate accords: {error}</p>
  {:else if accords.length}
    <ol class="palette-swatches" aria-describedby="main-accords-description">
      {#each accords as accord, index}
        <li style:--accord-fill={accordColors[index]} title={`Contributing notes: ${accord.contributingNotes.join(', ')}`}>
          <span class="palette-orb" aria-hidden="true"></span>
          <span class="palette-label">{accord.label}</span>
          <strong>{accord.relativeStrength}%</strong>
        </li>
      {/each}
    </ol>
  {:else}
    <p class="palette-state">Add categories to this fragrance’s notes to generate its accord profile.</p>
  {/if}
</section>
