<script lang="ts">
  import { tick } from 'svelte';
  import { parseTags } from '$lib/references';

  let { value = $bindable(), tags }: { value: string; tags: string[] } = $props();
  const id = $props.id();
  let input: HTMLInputElement;
  let caret = $state(0);
  let open = $state(false);
  let active = $state(-1);

  let start = $derived(value.slice(0, caret).lastIndexOf(',') + 1);
  let nextComma = $derived(value.indexOf(',', caret));
  let end = $derived(nextComma === -1 ? value.length : nextComma);
  let token = $derived(value.slice(start, end).trim());
  let suggestions = $derived.by(() => {
    const query = token.toLowerCase();
    const used = new Set(parseTags(`${value.slice(0, start)},${value.slice(end)}`).map((tag) => tag.toLowerCase()));
    return tags
      .filter((tag) => tag !== token && !used.has(tag.toLowerCase()) && tag.toLowerCase().includes(query))
      .sort((a, b) => Number(b.toLowerCase().startsWith(query)) - Number(a.toLowerCase().startsWith(query)))
      .slice(0, 6);
  });
  let expanded = $derived(open && suggestions.length > 0);

  function close() {
    open = false;
    active = -1;
  }

  function track(input: HTMLInputElement, reopen = false) {
    const position = input.selectionStart ?? input.value.length;
    if (!reopen && position === caret) return;
    caret = position;
    open = true;
    active = -1;
  }

  async function choose(tag: string) {
    const before = value.slice(0, start).trimEnd();
    const after = value.slice(end);
    const filled = `${before}${before ? ' ' : ''}${tag}`;
    value = filled + (after || ', ');
    caret = after ? filled.length : value.length;
    await tick();
    input.setSelectionRange(caret, caret);
    close();
  }

  async function handleKeys(event: KeyboardEvent) {
    if (event.isComposing) return;
    const count = suggestions.length;
    if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && count) {
      event.preventDefault();
      open = true;
      active = event.key === 'ArrowDown'
        ? (active + 1) % count
        : active <= 0 ? count - 1 : active - 1;
      await tick();
      document.getElementById(`${id}-option-${active}`)?.scrollIntoView({ block: 'nearest' });
    } else if (event.key === 'Enter' && expanded && suggestions[active]) {
      event.preventDefault();
      await choose(suggestions[active]);
    } else if (event.key === 'Escape' && expanded) {
      event.preventDefault();
      close();
    }
  }
</script>

<div class="field">
  <label for={`${id}-input`}>Tags</label>
  <div class="note-input-wrap">
    <input
      id={`${id}-input`}
      role="combobox"
      aria-autocomplete="list"
      aria-expanded={expanded}
      aria-controls={expanded ? `${id}-suggestions` : undefined}
      aria-activedescendant={expanded && suggestions[active] ? `${id}-option-${active}` : undefined}
      aria-describedby={`${id}-hint`}
      autocomplete="off"
      placeholder="Decants, samples"
      bind:this={input}
      {value}
      oninput={(event) => { value = event.currentTarget.value; track(event.currentTarget, true); }}
      onfocus={(event) => track(event.currentTarget, true)}
      onclick={(event) => track(event.currentTarget, true)}
      onselect={(event) => track(event.currentTarget)}
      onkeyup={(event) => track(event.currentTarget)}
      onblur={close}
      onkeydown={handleKeys}
    />
    {#if expanded}
      <div id={`${id}-suggestions`} class="note-suggestions tag-suggestions" role="listbox" aria-label="Saved tags">
        {#each suggestions as tag, index (tag)}
          <button
            id={`${id}-option-${index}`}
            type="button"
            role="option"
            aria-selected={active === index}
            class:highlighted={active === index}
            tabindex="-1"
            onpointerdown={(event) => event.preventDefault()}
            onclick={() => choose(tag)}
          >{tag}</button>
        {/each}
      </div>
    {/if}
  </div>
  <small id={`${id}-hint`}>Separate tags with commas.</small>
</div>

<style>
  .field label { margin-bottom: var(--space-2xs); }
  .tag-suggestions { max-height: 10rem; background-color: var(--color-card); }
  .tag-suggestions button { overflow-wrap: anywhere; }
</style>
