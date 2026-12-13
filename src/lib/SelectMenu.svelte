<script lang="ts" generics="T extends string">
  import { onMount, tick } from 'svelte';
  import NavIcon from './NavIcon.svelte';

  let { value = $bindable(), options, label, pill = false }: {
    value: T;
    options: { value: T; label: string }[];
    label: string;
    pill?: boolean;
  } = $props();
  const id = $props.id();
  let trigger: HTMLButtonElement;
  let popup: HTMLDivElement;
  let expanded = $state(false);
  let highlighted = $state(0);
  let search = '';
  let lastTyped = 0;
  const selected = $derived(options.find((option) => option.value === value));

  function position() {
    if (!expanded) return;
    const rect = trigger.getBoundingClientRect();
    const gutter = 12;
    const gap = 6;
    const width = Math.min(Math.max(rect.width, 200), window.innerWidth - gutter * 2);
    const below = window.innerHeight - rect.bottom - gutter - gap;
    const above = rect.top - gutter - gap;
    const upwards = below < Math.min(popup.scrollHeight, 280) && above > below;
    const height = Math.min(280, Math.max(44, upwards ? above : below));
    popup.style.width = `${width}px`;
    popup.style.maxHeight = `${height}px`;
    popup.style.left = `${Math.max(gutter, Math.min(rect.left, window.innerWidth - width - gutter))}px`;
    popup.style.top = `${upwards ? Math.max(gutter, rect.top - gap - Math.min(popup.scrollHeight, height)) : rect.bottom + gap}px`;
  }

  async function reveal(index = options.findIndex((option) => option.value === value)) {
    if (!options.length) return;
    highlighted = Math.max(0, index);
    popup.showPopover();
    expanded = true;
    position();
    await tick();
    scrollToHighlight();
  }

  function close() {
    popup.hidePopover();
    expanded = false;
    search = '';
  }

  function scrollToHighlight() {
    document.getElementById(`${id}-option-${highlighted}`)?.scrollIntoView({ block: 'nearest' });
  }

  function choose(index: number) {
    value = options[index].value;
    close();
    trigger.focus({ preventScroll: true });
  }

  async function keydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.metaKey || !options.length) return;
    if (event.altKey) {
      if (event.key === 'ArrowDown') { event.preventDefault(); await reveal(); }
      else if (event.key === 'ArrowUp' && expanded) { event.preventDefault(); close(); }
      return;
    }
    if (event.key === 'Tab') { if (expanded) close(); return; }
    if (event.key === 'Escape') { if (expanded) { event.preventDefault(); close(); } return; }
    if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
      event.preventDefault();
      if (!expanded) await reveal(event.key === 'Home' ? 0 : event.key === 'End' ? options.length - 1 : undefined);
      else {
        highlighted = event.key === 'Home' ? 0 : event.key === 'End' ? options.length - 1 :
          (highlighted + (event.key === 'ArrowDown' ? 1 : -1) + options.length) % options.length;
        await tick();
        scrollToHighlight();
      }
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      if (expanded) choose(highlighted); else await reveal();
    } else if (event.key.length === 1) {
      event.preventDefault();
      const now = Date.now();
      search = now - lastTyped > 700 ? event.key : search + event.key;
      lastTyped = now;
      const term = search.toLocaleLowerCase();
      const index = options.findIndex((option) => option.label.toLocaleLowerCase().startsWith(term));
      if (index >= 0) {
        if (!expanded) await reveal(index);
        else { highlighted = index; await tick(); scrollToHighlight(); }
      }
    }
  }

  onMount(() => {
    // The top layer avoids clipping inside toolbars and scroll containers.
    function dismissOutside(event: Event) {
      if (expanded && event.target instanceof Node && !trigger.contains(event.target) && !popup.contains(event.target)) close();
    }
    function escape(event: KeyboardEvent) {
      if (expanded && event.key === 'Escape') { event.preventDefault(); close(); trigger.focus({ preventScroll: true }); }
    }
    document.addEventListener('pointerdown', dismissOutside);
    document.addEventListener('focusin', dismissOutside);
    document.addEventListener('keydown', escape);
    window.addEventListener('resize', position);
    window.addEventListener('scroll', position, true);
    return () => {
      document.removeEventListener('pointerdown', dismissOutside);
      document.removeEventListener('focusin', dismissOutside);
      document.removeEventListener('keydown', escape);
      window.removeEventListener('resize', position);
      window.removeEventListener('scroll', position, true);
    };
  });
</script>

<button class="select-trigger" class:pill type="button" role="combobox" aria-label={label}
  aria-haspopup="listbox" aria-expanded={expanded} aria-controls={`${id}-options`}
  aria-activedescendant={expanded ? `${id}-option-${highlighted}` : undefined}
  disabled={!options.length} bind:this={trigger} onkeydown={keydown}
  onclick={() => expanded ? close() : reveal()}>
  <span>{selected?.label ?? label}</span><span class="select-chevron" aria-hidden="true"></span>
</button>
<div class="select-options" id={`${id}-options`} popover="manual" role="listbox" aria-label={label} bind:this={popup}>
  {#each options as option, index (option.value)}
    <button type="button" role="option" id={`${id}-option-${index}`} tabindex="-1"
      aria-selected={value === option.value} class:highlighted={highlighted === index}
      onpointerdown={(event) => event.preventDefault()} onpointermove={() => highlighted = index}
      onclick={() => choose(index)}>
      <span>{option.label}</span><span class="selection-mark">{#if value === option.value}<NavIcon name="check" size={18} />{/if}</span>
    </button>
  {/each}
</div>

<style>
  .select-trigger { display: inline-flex; align-items: center; justify-content: space-between; gap: var(--space-md); max-width: 100%; min-width: 0; min-height: 44px; padding: var(--space-xs) var(--space-sm); border: 1px solid var(--color-field-edge); border-radius: var(--radius-input); background: var(--color-card); color: var(--color-ink); font: inherit; font-weight: 650; text-align: start; }
  .select-trigger.pill { border-color: var(--color-rule); border-radius: var(--radius-pill); }
  .select-trigger:hover:not(:disabled), .select-trigger[aria-expanded='true'] { background: var(--color-paper-2); }
  .select-trigger > span:first-child { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .select-chevron { flex: none; width: 7px; height: 7px; margin: -3px var(--space-2xs) 0; border: solid var(--color-muted); border-width: 0 1.75px 1.75px 0; transform: rotate(45deg); }
  .select-options { position: fixed; inset: auto; box-sizing: border-box; margin: 0; padding: var(--space-2xs); overflow: auto; overscroll-behavior: contain; border: 1px solid var(--color-field-edge); border-radius: var(--radius-menu); background: var(--color-card); color: var(--color-ink); box-shadow: 0 8px 20px var(--color-shadow); font: var(--text-sm)/1.5 var(--font-body); }
  .select-options button { display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm); width: 100%; min-height: 44px; padding: var(--space-xs) var(--space-sm); border: 0; border-radius: var(--radius-input); background: transparent; color: inherit; text-align: start; font: inherit; }
  .select-options button > span:first-child { min-width: 0; overflow-wrap: anywhere; }
  .select-options button[aria-selected='true'] { color: var(--color-accent); font-weight: 700; }
  .select-options button.highlighted { background: var(--color-paper-3); }
  .selection-mark { display: grid; place-items: center; flex: 0 0 18px; }
</style>
