<script lang="ts">
  import type { Fragrance } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';

  let { fragrance, manual = false, onChange }: {
    fragrance: Fragrance;
    manual?: boolean;
    onChange: (id: number, priority?: number) => Promise<string | null>;
  } = $props();

  const maxPriority = 4_294_967_295;
  let draft = $state<number>();
  let saving = $state(false);
  let feedback = $state('');

  async function change(priority?: number) {
    if (fragrance.id === undefined) return;
    feedback = '';
    try {
      feedback = await onChange(fragrance.id, priority) ?? '';
      return true;
    } catch (cause) {
      feedback = `Could not save priority. ${String(cause)}`;
      return false;
    }
  }

  async function setPriority(event: SubmitEvent) {
    event.preventDefault();
    if (draft === undefined || saving || !Number.isInteger(draft) || draft < 0 || draft > maxPriority) return;
    saving = true;
    if (await change(draft)) draft = undefined;
    saving = false;
  }
</script>

<div class="priority-control" class:manual>
  <button
    class="priority-button"
    type="button"
    disabled={fragrance.priority >= maxPriority}
    aria-label={`Add one to priority for ${fragrance.name}. Current priority ${fragrance.priority}`}
    title="Add a recommendation"
    onclick={() => change()}
  >
    <span>Priority <strong aria-live="polite" aria-atomic="true">{fragrance.priority}</strong></span>
    <NavIcon name="add" size={15} />
  </button>
  {#if manual}
    <form class="priority-form" onsubmit={setPriority}>
      <label for="priority-value">Set priority</label>
      <div>
        <input class="text-input" id="priority-value" type="number" min="0" max={maxPriority} step="1"
          placeholder={String(fragrance.priority)} bind:value={draft} disabled={saving} required />
        <button class="primary-button" type="submit" disabled={saving || draft === undefined}>Set</button>
      </div>
    </form>
  {/if}
  {#if feedback}<p class="priority-feedback" role="alert">{feedback}</p>{/if}
</div>

<style>
  .priority-control { position: relative; z-index: 2; display: grid; justify-items: start; gap: var(--space-2xs); }
  .priority-control.manual { z-index: auto; display: flex; flex-wrap: wrap; align-items: end; gap: var(--space-sm); }
  .manual .priority-button { min-height: 44px; }
  .priority-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2xs);
    min-height: 34px;
    max-width: 100%;
    padding: var(--space-3xs) var(--space-xs);
    border: 1px solid var(--glass-line);
    border-radius: var(--radius-pill);
    background: var(--color-paper-2);
    color: var(--color-ink);
    font-size: var(--text-xs);
    font-weight: 600;
  }
  .priority-button strong { font-variant-numeric: tabular-nums; }
  .priority-button:hover:not(:disabled) { background: var(--glass-selection); border-color: var(--color-accent); }
  .priority-form { display: grid; gap: var(--space-2xs); max-width: 100%; }
  .priority-form label { font-size: var(--text-sm); font-weight: 600; }
  .priority-form div { display: flex; gap: var(--space-2xs); }
  .priority-form input { width: 15ch; min-width: 0; font-variant-numeric: tabular-nums; }
  .priority-feedback { margin: 0; font-size: var(--text-xs); overflow-wrap: anywhere; }
  .manual .priority-feedback { flex-basis: 100%; }
  @media (pointer: coarse) {
    .priority-button { min-height: 44px; }
  }
</style>
