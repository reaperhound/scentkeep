<script lang="ts">
  import NavIcon from './NavIcon.svelte';

  let { src, alt = '', fallback = 'bottle', loading = 'eager' }: {
    src: string;
    alt?: string;
    fallback?: 'bottle' | 'notes' | 'link';
    loading?: 'eager' | 'lazy';
  } = $props();
  let state = $state<'loading' | 'ready' | 'error'>('loading');

  function watchImage(node: HTMLImageElement) {
    state = 'loading';
    let cancelled = false;
    function failed() { if (!cancelled) state = 'error'; }
    async function loaded() {
      try { await node.decode(); }
      catch { failed(); return; }
      if (!cancelled) state = node.naturalWidth > 0 ? 'ready' : 'error';
    }
    node.addEventListener('load', loaded);
    node.addEventListener('error', failed);
    // Cached images can complete before the action mounts.
    if (node.complete) {
      if (node.naturalWidth > 0) void loaded();
      else failed();
    }
    return { destroy() {
      cancelled = true;
      node.removeEventListener('load', loaded);
      node.removeEventListener('error', failed);
    } };
  }
</script>

{#key src}
  <img {src} {alt} {loading} decoding="async" class:image-ready={state === 'ready'} use:watchImage />
{/key}
{#if state === 'loading'}
  <span class="image-state" role="status"><span class="image-spinner" aria-hidden="true"></span><span class="visually-hidden">Loading image…</span></span>
{:else if state === 'error'}
  <span class="image-state" role="img" aria-label={alt ? `Image unavailable for ${alt}` : 'Image unavailable'}><NavIcon name={fallback} size={32} /></span>
{/if}

<style>
  img { opacity: 0; transition: opacity 180ms var(--ease-out); }
  img.image-ready { opacity: 1; }
  .image-state { position: absolute; inset: var(--image-state-inset, 0); display: grid; place-items: center; color: var(--image-state-color, var(--color-muted)); pointer-events: none; }
  .image-spinner { width: 24px; height: 24px; border: 2px solid currentColor; border-right-color: transparent; border-radius: 50%; animation: image-spin .8s linear infinite; }
  @keyframes image-spin { to { transform: rotate(360deg); } }
  @media (prefers-reduced-motion: reduce) { img { transition: none; } .image-spinner { animation: none; } }
</style>
