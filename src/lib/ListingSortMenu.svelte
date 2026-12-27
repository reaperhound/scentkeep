<script lang="ts">
  import SelectMenu from './SelectMenu.svelte';
  import { dateSortOptions, type ListingSort } from './date-sort';

  let { value = $bindable(), label, defaultLabel }: {
    value: ListingSort;
    label: string;
    defaultLabel?: string;
  } = $props();
</script>

<SelectMenu {label} bind:value options={defaultLabel ? [{ value: 'default', label: defaultLabel }, ...dateSortOptions] : [...dateSortOptions]} />
