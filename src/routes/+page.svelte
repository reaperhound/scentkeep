<script lang="ts">
  import { compareByDate, type ListingSort } from '$lib/date-sort';
  import { onMount, tick } from 'svelte';
  import { installButtonSounds } from '$lib/buttonSounds';
  import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
  import { isTauri } from '@tauri-apps/api/core';
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { check, type Update } from '@tauri-apps/plugin-updater';
  import { relaunch } from '@tauri-apps/plugin-process';
  import { activeBackendTasks, backend, type AccordBar, type BackupStatus, type CsvImportReport, type Fragrance, type FragranceAccordIndex, type NoteImage, type NoteMetadataCandidate, type NoteMetadataProgress, type NoteUsage, type ParfumoNote, type ParfumoStatus, type WebdavBackup } from '$lib/backend';
  import NavIcon from '$lib/NavIcon.svelte';
  import { needsAccordNormalization } from '$lib/accordCategories';
  import AppDialogs from '$lib/screens/AppDialogs.svelte';
  import DashboardScreen from '$lib/screens/DashboardScreen.svelte';
  import CollectionScreen from '$lib/screens/CollectionScreen.svelte';
  import DetailsScreen from '$lib/screens/DetailsScreen.svelte';
  import EditorScreen from '$lib/screens/EditorScreen.svelte';
  import NotesScreen from '$lib/screens/NotesScreen.svelte';
  import NoteDetailScreen from '$lib/screens/NoteDetailScreen.svelte';
  import FragranceFinderScreen from '$lib/screens/FragranceFinderScreen.svelte';
  import ListsScreen from '$lib/screens/ListsScreen.svelte';
  import ReferencesScreen from '$lib/screens/ReferencesScreen.svelte';
  import SettingsScreen from '$lib/screens/SettingsScreen.svelte';
  import { mountLiquidGlass } from '$lib/liquidGlass';
  import './redesign.css';
  import './sakuga.css';
  import './perfume-cards.css';
  import './liquid-glass.css';

  let glassDefinitions: SVGDefsElement;
  let backgroundPaused = $state(false);
  onMount(() => mountLiquidGlass(glassDefinitions));
  onMount(syncBackgroundVisibility);

  function syncBackgroundVisibility() {
    backgroundPaused = document.hidden;
  }

  $effect(() => {
    if (isTauri() ? updateSupportReady && !mobileApp : !/Android|iPhone|iPad|iPod/i.test(navigator.userAgent)) {
      return installButtonSounds();
    }
  });

  const blank = (): Fragrance => ({ collection: '', name: '', brand: '', year: new Date().getFullYear(), audience: 'Unisex', concentration: 'Eau de Parfum', description: '', topNotes: [], heartNotes: [], baseNotes: [], perfumer: '', bottleRating: null, ratings: { scent: null, longevity: null, sillage: null, bottle: null, valueForMoney: null }, ratingCount: null, priority: 0, imageUrl: '', shelf: 'Collection', bottlesOwned: 0, bottlesFinished: 0, favourite: false, priceBought: null, currentPrice: null });
  const ratingFields = [{ key: 'scent', label: 'Scent' }, { key: 'longevity', label: 'Longevity' }, { key: 'sillage', label: 'Sillage' }, { key: 'bottle', label: 'Bottle' }, { key: 'valueForMoney', label: 'Value for money' }] as const;
  function overallRating(ratings: Fragrance['ratings']): number | null {
    const values = ratingFields.map(({ key }) => ratings[key]).filter((value): value is number => value !== null && Number.isFinite(value));
    return values.length ? Math.round(values.reduce((sum, value) => sum + value, 0) / values.length * 10) / 10 : null;
  }
  let fragrance = $state<Fragrance>(blank());
  let importedFragranceNotes = $state<ParfumoNote[]>([]);
  let entries = $state<Fragrance[]>([]);
  let editorVersion = $state(0);
  let view = $state<'dashboard' | 'form' | 'library' | 'notes' | 'note-detail' | 'finder' | 'references' | 'lists' | 'detail' | 'settings'>('dashboard');
  let collectionLoading = $state(true);
  let collectionError = $state('');
  let selectedList = $state('');
  let restoreVersion = $state(0);
  let detailOrigin = $state<'lists' | 'dashboard' | 'library' | 'note-detail' | 'finder'>('library');
  let finderOpened = $state(false);
  let selectedNote = $state('');
  let noteOrigin = $state<'notes' | 'dashboard'>('notes');
  const noteBackLabel = $derived(noteOrigin === 'dashboard' ? 'Back to dashboard' : 'Back to perfume notes');
  let notePairing = $state('');
  let noteUsage = $state<NoteUsage | null>(null);
  let noteUsageError = $state('');
  let noteUsageRequest = 0;
  let brandsMode = $state(false);
  let activeShelf = $state<'Collection' | 'Wishlist' | 'Empties'>('Collection');
  const inNotes = $derived(view === 'notes' || (noteOrigin === 'notes' && (view === 'note-detail' || (view === 'detail' && detailOrigin === 'note-detail'))));
  const detailOriginLabel = $derived(detailOrigin === 'lists' ? selectedList || 'Custom lists' : detailOrigin === 'dashboard' ? 'Dashboard' : detailOrigin === 'note-detail' ? selectedNote : detailOrigin === 'finder' ? 'Fragrance Finder' : brandsMode ? 'Brands' : activeShelf);
  const detailBackLabel = $derived(`Back to ${detailOrigin === 'note-detail' ? selectedNote : detailOriginLabel.toLowerCase()}`);
  const editorParentLabel = $derived(brandsMode ? 'Brands' : fragrance.shelf);
  let collectionFilter = $state<Fragrance['shelf'] | null>(null);
  // Capture the outgoing list before Svelte replaces its DOM, then restore
  // after the destination (including its pagination) has rendered.
  const listScrollPositions = new Map<string, number>();
  let previousScreen = '';
  $effect.pre(() => {
    const screen = view === 'library' ? `library:${brandsMode ? 'Brands' : activeShelf}` : view;
    if (screen === previousScreen) return;
    if (previousScreen === 'notes' || previousScreen === 'note-detail' || previousScreen === 'finder' || previousScreen.startsWith('library:')) {
      listScrollPositions.set(previousScreen, window.scrollY);
    }
    previousScreen = screen;
    void tick().then(() => {
      if (previousScreen === screen) {
        window.scrollTo({ top: listScrollPositions.get(screen) ?? 0, behavior: 'instant' });
      }
    });
  });

  let sidebarCollapsed = $state(false);
  let profileName = $state('Scentkeeper');
  let profilePicture = $state('');
  let draftProfileName = $state('');
  let draftProfilePicture = $state('');
  let profilePictureUrl = $state('');
  let profileDialogOpen = $state(false);
  let mobileSidebarOpen = $state(false);
  let mobileMenuButton: HTMLButtonElement;
  let drawerCloseButton: HTMLButtonElement;
  let lastNavigationButton: HTMLButtonElement;

  async function openNavigation() {
    mobileSidebarOpen = true;
    await tick();
    if (mobileSidebarOpen) drawerCloseButton.focus();
  }

  async function closeNavigation() {
    if (!mobileSidebarOpen) return;
    mobileSidebarOpen = false;
    await tick();
    if (!mobileSidebarOpen) mobileMenuButton.focus({ preventScroll: true });
  }

  function handleNavigationKeys(event: KeyboardEvent) {
    if (!mobileSidebarOpen || event.defaultPrevented) return;
    if (event.key === 'Escape') {
      event.preventDefault();
      void closeNavigation();
    } else if (event.key === 'Tab') {
      const edge = event.shiftKey ? drawerCloseButton : lastNavigationButton;
      if (document.activeElement !== edge) return;
      event.preventDefault();
      (event.shiftKey ? lastNavigationButton : drawerCloseButton).focus();
    }
  }

  onMount(() => {
    const desktop = matchMedia('(width > 70rem)');
    const closeOnDesktop = () => { if (desktop.matches) mobileSidebarOpen = false; };
    desktop.addEventListener('change', closeOnDesktop);
    return () => desktop.removeEventListener('change', closeOnDesktop);
  });
  let selectedId = $state<number | null>(null);
  let fragranceAccords = $state<AccordBar[]>([]);
  let fragranceAccordsLoading = $state(false);
  let fragranceAccordsError = $state('');
  let accordRequestVersion = 0;
  let noteImages = $state<NoteImage[]>([]);
  let noteLibraryLoading = $state(true);
  let noteLibraryError = $state('');
  let accordIndex = $state<FragranceAccordIndex>({});
  let accordIndexLoading = $state(true);
  let accordIndexError = $state('');
  let accordIndexRetry = $state(0);

  $effect(() => {
    // Both views use the same index and refresh it when the library changes.
    void noteImages;
    void accordIndexRetry;
    if (collectionLoading || collectionError || noteLibraryLoading || !entries.length) return;
    let current = true;
    accordIndexLoading = true;
    accordIndexError = '';
    backend.listFragranceAccords().then((index) => {
      if (current) accordIndex = index;
    }).catch((cause) => {
      if (current) accordIndexError = String(cause);
    }).finally(() => {
      if (current) accordIndexLoading = false;
    });
    return () => { current = false; };
  });

  function retryAccordIndex() { accordIndexRetry += 1; }
  let noteSearch = $state('');
  let notesNeedReviewOnly = $state(false);
  let newNoteName = $state('');
  let parfumoNotes = $state<ParfumoNote[]>([]);
  let searchingParfumoNotes = $state(false);
  let parfumoNoteError = $state('');
  let savingParfumoNote = $state(false);
  let parfumoResultsOpen = $state(false);
  let highlightedParfumoIndex = $state(-1);
  let noteSearchVersion = 0;
  let editingNote = $state('');
  let editedNoteName = $state('');
  let savingNoteImage = $state('');
  let noteImageDrafts = $state<Record<string, string>>({});
  let editingNoteCategories = $state('');
  let noteCategoryDraft = $state('');
  let refreshingNoteMetadata = $state<'missing' | 'existing' | null>(null);
  let noteMetadataProgress = $state<NoteMetadataProgress | null>(null);
  const pendingNoteMetadata: Partial<Record<'missing' | 'existing', NoteMetadataCandidate[]>> = {};
  const NOTE_METADATA_BATCH_SIZE = 2;
  let error = $state('');
  let success = $state('');
  let saving = $state(false);
  let visibleBackendTask = $state('');
  let backupStatus = $state<BackupStatus>({ state: 'idle', error: null });
  let showBackupProgress = $state(false);
  let closeBackupDialogOpen = $state(false);
  let allowCloseWithPendingBackup = false;
  let notePage = $state(1);
  type CsvKind = 'fragrances' | 'notes';
  let noteListElement = $state<HTMLDivElement>();
  let csvBusy = $state(false);
  let csvReport = $state<{ kind: CsvKind; result: CsvImportReport } | null>(null);
  let backupFolder = $state<string | null>(null);
  let backupDialogOpen = $state(false);
  let choosingBackupFolder = $state(false);
  let webdavBackup = $state<WebdavBackup | null>(null);
  let webdavUrl = $state('');
  let webdavUsername = $state('');
  let webdavPassword = $state('');
  let webdavBusy = $state(false);
  let webdavSyncing = $state(false);
  let parfumoStatus = $state<ParfumoStatus | null>(null);
  let parfumoBusy = $state(false);
  let parfumoLoginOpen = $state(false);
  let availableUpdate = $state<Update | null>(null);
  let updateMessage = $state('');
  let checkingUpdate = $state(false);
  let installingUpdate = $state(false);
  let canInstallUpdate = $state(true);
  let mobileApp = $state(false);
  let imageMenu = $state<{ id: number; x: number; y: number } | null>(null);
  let imageMenuButton = $state<HTMLButtonElement>();
  let imageMenuOrigin: HTMLElement | null = null;
  let copyingImage = $state(false);
  let imageCopyFeedback = $state<{ text: string; failed: boolean } | null>(null);
  let imageCopyTimer: ReturnType<typeof setTimeout> | undefined;
  const canCopyImage = $derived(!mobileApp && isTauri());
  onMount(() => () => clearTimeout(imageCopyTimer));

  async function openImageMenu(event: MouseEvent) {
    if (!canCopyImage || !(event.target instanceof Element)) return;
    const container = event.target.closest<HTMLElement>('[data-copy-fragrance]');
    const image = container?.querySelector<HTMLImageElement>('img.image-ready');
    if (!image || !container?.dataset.copyFragrance) return;
    // The collection card's stretched button sits over the bottle.
    if (event.target !== image && !event.target.closest('.fragrance-open')) return;
    const bounds = image.getBoundingClientRect();
    if (event.clientX < bounds.left || event.clientX > bounds.right ||
        event.clientY < bounds.top || event.clientY > bounds.bottom) return;

    event.preventDefault();
    imageMenuOrigin = event.target.closest('button') ?? document.querySelector('.fragrance-actions .detail-back');
    imageMenu = { id: Number(container.dataset.copyFragrance), x: event.clientX, y: event.clientY };
    await tick();
    if (imageMenu) imageMenuButton?.focus({ preventScroll: true });
  }

  function closeImageMenu(restoreFocus = false) {
    if (!imageMenu) return;
    imageMenu = null;
    if (restoreFocus) imageMenuOrigin?.focus({ preventScroll: true });
    imageMenuOrigin = null;
  }

  async function copyFragranceImage(id: number) {
    closeImageMenu(true);
    if (copyingImage) return;
    clearTimeout(imageCopyTimer);
    copyingImage = true;
    imageCopyFeedback = { text: 'Copying image…', failed: false };
    try {
      await backend.copyFragranceImage(id);
      imageCopyFeedback = { text: 'Image copied', failed: false };
    } catch (cause) {
      imageCopyFeedback = { text: String(cause), failed: true };
    } finally {
      copyingImage = false;
      imageCopyTimer = setTimeout(() => imageCopyFeedback = null, 4500);
    }
  }
  let updateSupportReady = $state(false);
  const LIST_PAGE_SIZE = 12;
  const allNotes = $derived(noteImages.map((note) => note.name).sort((a, b) => a.localeCompare(b)));
  const noteImagesByName = $derived(new Map(noteImages.map((note) => [note.name.toLocaleLowerCase(), note])));
  const notesNeedingReview = $derived(new Set(noteImages
    .filter((note) => needsAccordNormalization(note.categories))
    .map((note) => note.name)));
  let noteSort = $state<ListingSort>('default');
  const visibleNotes = $derived.by(() => {
    const query = noteSearch.trim().toLocaleLowerCase();
    const matching = allNotes.filter((note) => {
      if (notesNeedReviewOnly && !notesNeedingReview.has(note)) return false;
      const name = note.toLocaleLowerCase();
      return name.includes(query) ||
        noteImagesByName.get(name)?.categories.some((category) => category.toLocaleLowerCase().includes(query));
    });
    if (noteSort === 'default') {
      return matching.sort((a, b) => Number(notesNeedingReview.has(b)) - Number(notesNeedingReview.has(a)));
    }
    return matching.sort((a, b) => compareByDate(
      noteImagesByName.get(a.toLocaleLowerCase()) ?? {},
      noteImagesByName.get(b.toLocaleLowerCase()) ?? {},
      noteSort
    ));
  });
  const selectedFragrance = $derived(entries.find((item) => item.id === selectedId));
  const notePageCount = $derived(Math.max(1, Math.ceil(visibleNotes.length / LIST_PAGE_SIZE)));
  const currentNotePage = $derived(Math.min(notePage, notePageCount));
  const pagedNotes = $derived(visibleNotes.slice((currentNotePage - 1) * LIST_PAGE_SIZE, currentNotePage * LIST_PAGE_SIZE));

  $effect(() => {
    noteSearch;
    notesNeedReviewOnly;
    noteSort;
    notePage = 1;
  });

  async function changeNotePage(page: number) {
    if (page < 1 || page > notePageCount || page === currentNotePage) return;
    notePage = page;
    await tick();
    if (view !== 'notes' || currentNotePage !== page) return;
    noteListElement?.focus({ preventScroll: true });
    noteListElement?.scrollIntoView({ behavior: 'instant', block: 'start' });
  }

  $effect(() => {
    const tasks = $activeBackendTasks;
    if (tasks.length === 0) {
      visibleBackendTask = '';
      return;
    }
    const timer = setTimeout(() => visibleBackendTask = tasks[tasks.length - 1], 350);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    if (backupStatus.state !== 'running' && backupStatus.state !== 'queued') {
      showBackupProgress = false;
      return;
    }
    const timer = setTimeout(() => showBackupProgress = true, 350);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const query = newNoteName.trim();
    const version = ++noteSearchVersion;
    parfumoNotes = [];
    highlightedParfumoIndex = -1;
    parfumoNoteError = '';
    searchingParfumoNotes = false;
    if (view !== 'notes' || !parfumoStatus?.connected || query.length < 2) return;
    const timer = setTimeout(async () => {
      searchingParfumoNotes = true;
      try {
        const results = await backend.searchParfumoNotes(query);
        if (version === noteSearchVersion) {
          parfumoNotes = results;
          highlightedParfumoIndex = -1;
        }
      } catch (e) {
        if (version === noteSearchVersion) parfumoNoteError = String(e);
      } finally {
        if (version === noteSearchVersion) searchingParfumoNotes = false;
      }
    }, 300);
    return () => clearTimeout(timer);
  });

  async function loadCollection() {
    collectionLoading = true;
    collectionError = '';
    try { entries = await backend.listFragrances(); }
    catch (cause) { collectionError = String(cause) || 'Could not load your fragrances.'; }
    finally { collectionLoading = false; }
  }

  async function loadNoteLibrary() {
    noteLibraryLoading = true;
    noteLibraryError = '';
    try { noteImages = await backend.listNoteImages(); }
    catch (cause) { noteLibraryError = error = String(cause); }
    finally { noteLibraryLoading = false; }
  }

  onMount(async () => {
    profileName = localStorage.getItem('scentkeep.profile.name') || 'Scentkeeper';
    profilePicture = localStorage.getItem('scentkeep.profile.picture') || '';

    const collectionRequest = loadCollection();
    const noteImagesRequest = loadNoteLibrary();
    if (!isTauri()) {
      await Promise.all([collectionRequest, noteImagesRequest]);
      return;
    }

    const backupSettingsRequest = Promise.allSettled([backend.getBackupFolder(), backend.getWebdavBackup()]).then(([backupFolderResult, webdavBackupResult]) => {
      if (backupFolderResult.status === 'fulfilled') backupFolder = backupFolderResult.value;
      if (webdavBackupResult.status === 'fulfilled') {
        webdavBackup = webdavBackupResult.value;
        if (webdavBackup) { webdavUrl = webdavBackup.url; webdavUsername = webdavBackup.username; }
      }
      if (backupFolderResult.status === 'fulfilled' && webdavBackupResult.status === 'fulfilled') backupDialogOpen = !backupFolder && !webdavBackup;
      else {
        const cause = backupFolderResult.status === 'rejected' ? backupFolderResult.reason : webdavBackupResult.status === 'rejected' ? webdavBackupResult.reason : '';
        error = `Could not load backup settings: ${String(cause)}`;
      }
    });
    const updateSupportRequest = Promise.all([invoke<boolean>('can_install_update'), invoke<boolean>('is_mobile')]).then(([supported, mobile]) => {
      canInstallUpdate = supported;
      mobileApp = mobile;
      document.documentElement.classList.toggle('native-mobile', mobile);
      updateSupportReady = true;
    });
    await Promise.allSettled([collectionRequest, noteImagesRequest, backupSettingsRequest]);
    if (webdavBackup) await syncFromWebdav(true);
    const parfumoRequest = backend.parfumoStatus().then(async (status) => {
      parfumoStatus = status;
      if (!status.connected) return;
      await refreshNoteMetadata('missing', false);
    }).catch((cause) => error = `Could not load Parfumo connection: ${String(cause)}`);

    await Promise.allSettled([updateSupportRequest, parfumoRequest]);
    void checkForUpdates(true);
  });

  onMount(() => {
    if (!isTauri()) return;
    let disposed = false;
    let backupEventCount = 0;
    let stopBackupEvents: (() => void) | undefined;
    let stopRestoreEvents: (() => void) | undefined;
    let stopCloseEvents: (() => void) | undefined;
    void (async () => {
      stopBackupEvents = await listen<BackupStatus>('backup-status', (event) => {
        backupEventCount += 1;
        backupStatus = event.payload;
        if (backupStatus.state !== 'running' && backupStatus.state !== 'queued') closeBackupDialogOpen = false;
      });
      if (disposed) { stopBackupEvents(); return; }
      stopRestoreEvents = await listen('webdav-restored', () => {
        restoreVersion++;
        void refreshNotesAndFragrances().catch(cause => error = String(cause));
      });
      if (disposed) { stopRestoreEvents(); return; }
      const eventsBeforeStatus = backupEventCount;
      const initialBackupStatus = await backend.getBackupStatus();
      if (backupEventCount === eventsBeforeStatus) backupStatus = initialBackupStatus;
      stopCloseEvents = await getCurrentWindow().onCloseRequested((event) => {
        if (allowCloseWithPendingBackup) return;
        if (backupStatus.state === 'running' || backupStatus.state === 'queued') {
          event.preventDefault();
          closeBackupDialogOpen = true;
        }
      });
      if (disposed) stopCloseEvents();
    })().catch((cause) => error = `Could not monitor backups: ${String(cause)}`);
    return () => { disposed = true; stopRestoreEvents?.(); stopBackupEvents?.(); stopCloseEvents?.(); };
  });

  async function closeWithPendingBackup() {
    allowCloseWithPendingBackup = true;
    try { await getCurrentWindow().close(); }
    catch (cause) { allowCloseWithPendingBackup = false; error = `Could not close the app: ${String(cause)}`; }
  }

  function editProfile() { draftProfileName = profileName; draftProfilePicture = profilePicture; profilePictureUrl = profilePicture.startsWith('http') ? profilePicture : ''; profileDialogOpen = true; }
  function saveProfile() { profileName = draftProfileName.trim() || 'Scentkeeper'; profilePicture = draftProfilePicture; localStorage.setItem('scentkeep.profile.name', profileName); localStorage.setItem('scentkeep.profile.picture', profilePicture); profileDialogOpen = false; }
  async function checkForUpdates(silent = false) {
    if (!isTauri() || checkingUpdate || installingUpdate) return;
    if (!updateSupportReady) return;
    if (mobileApp) {
      if (!silent) await openUrl('https://github.com/reaperhound/scentkeep/releases/latest');
      return;
    }
    checkingUpdate = true;
    if (!silent) updateMessage = '';
    try {
      availableUpdate = await check();
      updateMessage = availableUpdate
        ? canInstallUpdate ? `Version ${availableUpdate.version} is available.` : `Version ${availableUpdate.version} is available. Download the package for your Linux distribution from the release page.`
        : silent ? '' : 'You are up to date.';
    } catch (e) {
      updateMessage = `Could not check for updates: ${String(e)}`;
    } finally { checkingUpdate = false; }
  }

  async function installUpdate() {
    if (!availableUpdate || installingUpdate) return;
    installingUpdate = true;
    updateMessage = 'Downloading update…';
    try {
      await availableUpdate.downloadAndInstall((event) => {
        if (event.event === 'Finished') updateMessage = 'Installing update…';
      });
      updateMessage = 'Restarting to finish the update…';
      await relaunch();
    } catch (e) {
      updateMessage = `Could not install update: ${String(e)}`;
      installingUpdate = false;
    }
  }

  async function refreshNotesAndFragrances() {
    entries = await backend.listFragrances();
    noteImages = await backend.listNoteImages();
  }
  function replaceNoteLocally(updated: NoteImage, previousName = updated.name) {
    const key = previousName.toLocaleLowerCase();
    const index = noteImages.findIndex((note) => note.name.toLocaleLowerCase() === key);
    noteImages = index < 0
      ? [...noteImages, updated]
      : noteImages.map((note, noteIndex) => noteIndex === index ? updated : note);
  }
  function updateFragranceLocally(updated: Fragrance) {
    const index = entries.findIndex((item) => item.id === updated.id);
    entries = index < 0
      ? [updated, ...entries]
      : entries.map((item, itemIndex) => itemIndex === index ? { ...updated, priority: item.priority } : item);
  }

  const priorityChanges = new Map<number, Promise<string | null>>();
  async function changeFragrancePriority(id: number, priority?: number) {
    const previous = priorityChanges.get(id);
    const change = (async () => {
      await previous?.catch(() => {});
      const { backupError, ...updated } = await backend.changeFragrancePriority(id, priority);
      entries = entries.map((item) => item.id === id ? { ...item, ...updated } : item);
      return backupError;
    })();
    priorityChanges.set(id, change);
    try {
      return await change;
    } finally {
      if (priorityChanges.get(id) === change) priorityChanges.delete(id);
    }
  }
  function normalizedFragrance(item: Fragrance) {
    const normalizeNotes = (notes: string[]) => notes.map((note) => note.trim()).filter(Boolean);
    return {
      ...item,
      collection: item.collection.trim(),
      name: item.name.trim(),
      brand: item.brand.trim(),
      concentration: item.concentration.trim(),
      description: item.description.trim(),
      topNotes: normalizeNotes(item.topNotes),
      heartNotes: normalizeNotes(item.heartNotes),
      baseNotes: normalizeNotes(item.baseNotes),
      perfumer: item.perfumer.trim(),
      imageUrl: item.imageUrl.trim(),
      ratings: { ...item.ratings }
    };
  }
  async function chooseBackupFolder() {
    choosingBackupFolder = true;
    try {
      const folder = await openDialog({ directory: true, multiple: false, title: 'Choose a CSV backup folder' });
      if (!folder || Array.isArray(folder)) return;
      await backend.setBackupFolder(folder);
      backupFolder = folder;
      backupDialogOpen = false;
      success = 'Automatic CSV backups are enabled.';
      error = '';
    } catch (e) { error = `Could not set backup folder: ${String(e)}`; }
    finally { choosingBackupFolder = false; }
  }
  async function saveWebdavBackup(event: SubmitEvent) {
    event.preventDefault();
    webdavBusy = true;
    try {
      webdavBackup = await backend.setWebdavBackup(webdavUrl, webdavUsername, webdavPassword);
      webdavUrl = webdavBackup.url;
      webdavUsername = webdavBackup.username;
      webdavPassword = '';
      backupDialogOpen = false;
      success = 'WebDAV connected. Backups will upload after changes.';
      error = '';
      if (webdavBackup.needsSync) await syncFromWebdav();
    } catch (e) { error = `Could not connect WebDAV backup: ${String(e)}`; }
    finally { webdavBusy = false; }
  }
  async function disconnectWebdavBackup() {
    webdavBusy = true;
    try {
      await backend.disconnectWebdavBackup();
      webdavBackup = null;
      webdavPassword = '';
      success = 'WebDAV backup disconnected.';
      error = '';
    } catch (e) { error = `Could not disconnect WebDAV backup: ${String(e)}`; }
    finally { webdavBusy = false; }
  }
  async function syncFromWebdav(silent = false) {
    if (webdavSyncing) return;
    webdavSyncing = true;
    error = ''; success = '';
    try {
      const report = await backend.syncFromWebdav();
      if (webdavBackup) webdavBackup = { ...webdavBackup, needsSync: false };
      if (report || silent) await refreshNotesAndFragrances();
      if (!report) {
        if (!silent) success = 'WebDAV is up to date.';
        return;
      }
      if (!silent) success = `Synced from WebDAV. Added ${report.fragrancesAdded} fragrances, ${report.notesAdded} notes, and ${report.referencesAdded} references. Updated ${report.fragrancesUpdated} fragrances and ${report.notesUpdated} notes.`;
    } catch (e) { error = `Could not sync from WebDAV: ${String(e)}`; }
    finally { webdavSyncing = false; }
  }
  async function exportCsv(kind: CsvKind) {
    error = ''; success = ''; csvReport = null;
    try {
      const path = await saveDialog({
        defaultPath: kind === 'fragrances' ? 'scentkeep-fragrances.csv' : 'scentkeep-notes.csv',
        filters: [{ name: 'CSV files', extensions: ['csv'] }]
      });
      if (!path) return;
      csvBusy = true;
      if (kind === 'fragrances') await backend.exportFragrancesCsv(path);
      else await backend.exportNotesCsv(path);
      success = `${kind === 'fragrances' ? 'Fragrances' : 'Notes'} exported to CSV.`;
    } catch (e) { error = String(e); }
    finally { csvBusy = false; }
  }
  async function importCsv(event: Event, kind: CsvKind) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file) return;
    error = ''; success = ''; csvReport = null;
    if (!file.name.toLowerCase().endsWith('.csv')) {
      error = 'Excel workbooks are not supported. Save the sheet as a CSV file, then import it.';
      return;
    }
    csvBusy = true;
    try {
      const content = await file.text();
      const result = kind === 'fragrances'
        ? await backend.importFragrancesCsv(content)
        : await backend.importNotesCsv(content);
      await refreshNotesAndFragrances();
      csvReport = { kind, result };
    } catch (e) { error = String(e); }
    finally { csvBusy = false; }
  }
  async function createNote() {
    if (savingParfumoNote) return;
    error = ''; success = '';
    try {
      const created = await backend.createNote(newNoteName);
      replaceNoteLocally(created);
      success = `${newNoteName.trim()} added to your notes.`;
      newNoteName = '';
    } catch (e) { error = String(e); }
  }
  function handleParfumoNoteKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      parfumoResultsOpen = false;
      highlightedParfumoIndex = -1;
    } else if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && parfumoStatus?.connected && parfumoNotes.length && !searchingParfumoNotes && !savingParfumoNote) {
      event.preventDefault();
      parfumoResultsOpen = true;
      highlightedParfumoIndex = event.key === 'ArrowDown'
        ? (highlightedParfumoIndex + 1) % parfumoNotes.length
        : highlightedParfumoIndex < 0 ? parfumoNotes.length - 1 : (highlightedParfumoIndex - 1 + parfumoNotes.length) % parfumoNotes.length;
      const index = highlightedParfumoIndex;
      void tick().then(() => {
        if (parfumoResultsOpen && highlightedParfumoIndex === index)
          document.getElementById(`parfumo-note-option-${index}`)?.scrollIntoView({ block: 'nearest' });
      });
    } else if (event.key === 'Enter' && parfumoResultsOpen && highlightedParfumoIndex >= 0 && parfumoNotes[highlightedParfumoIndex] && !searchingParfumoNotes && !savingParfumoNote) {
      event.preventDefault();
      void selectParfumoNote(parfumoNotes[highlightedParfumoIndex]);
    }
  }
  async function selectParfumoNote(note: ParfumoNote) {
    if (savingParfumoNote) return;
    error = ''; success = ''; savingParfumoNote = true; parfumoResultsOpen = false; highlightedParfumoIndex = -1;
    try {
      const saved = await backend.saveParfumoNote(note);
      replaceNoteLocally(saved);
      newNoteName = '';
      success = `${note.name} saved from Parfumo.`;
    } catch (e) { error = String(e); }
    finally { savingParfumoNote = false; }
  }
  async function renameNote(oldName: string) {
    error = ''; success = '';
    try {
      const renamed = await backend.renameNote(oldName, editedNoteName);
      replaceNoteLocally(renamed, oldName);
      entries = await backend.listFragrances();
      success = `${oldName} renamed to ${renamed.name}.`;
      editingNote = ''; editedNoteName = '';
    } catch (e) { error = String(e); }
  }
  async function deleteNote(name: string) {
    if (!window.confirm(`Are you sure you want to delete the note "${name}"? It will also be removed from all fragrances.`)) return;
    error = ''; success = '';
    try {
      await backend.deleteNote(name);
      noteImages = noteImages.filter((note) => note.name.toLocaleLowerCase() !== name.toLocaleLowerCase());
      entries = await backend.listFragrances();
      success = `${name} deleted from your notes and fragrances.`;
    } catch (e) { error = String(e); }
  }
  function imageFor(note: string) {
    return noteImagesByName.get(note.toLocaleLowerCase())?.imageUrl;
  }
  function parfumoThumbnail(imageUrl: string, width = 64) {
    if (!imageUrl.startsWith('https://media.parfumo.com/notes_png/')) return imageUrl;
    const thumbnail = new URL(imageUrl);
    thumbnail.searchParams.set('width', String(width));
    thumbnail.searchParams.set('aspect_ratio', '1:1');
    return thumbnail.toString();
  }
  async function setNoteImage(note: string) {
    if (savingNoteImage) return;
    const imageUrl = noteImageDrafts[note] ?? '';
    error = ''; success = '';
    savingNoteImage = note;
    try {
      const updated = await backend.setNoteImage(note, imageUrl);
      replaceNoteLocally(updated);
      noteImageDrafts[note] = '';
      success = `Image link saved for ${note}.`;
    } catch (e) { error = String(e); }
    finally { savingNoteImage = ''; }
  }
  async function removeNoteImage(note: string) {
    if (savingNoteImage) return;
    error = ''; success = '';
    savingNoteImage = note;
    try {
      const updated = await backend.removeNoteImage(note);
      replaceNoteLocally(updated);
      success = `Image removed from ${note}.`;
    } catch (e) { error = String(e); }
    finally { savingNoteImage = ''; }
  }
  async function saveNoteCategories(note: string) {
    error = ''; success = '';
    try {
      const updated = await backend.setNoteCategories(note, noteCategoryDraft);
      replaceNoteLocally(updated);
      if (editingNoteCategories === note) editingNoteCategories = '';
      success = `Categories saved for ${note}.`;
    } catch (e) { error = String(e); }
  }
  async function refreshNoteMetadata(scope: 'missing' | 'existing', interactive = true) {
    if (refreshingNoteMetadata) return;
    if (interactive) { error = ''; success = ''; }
    refreshingNoteMetadata = scope;
    noteMetadataProgress = { checked: 0, total: null, updated: 0, failed: 0 };

    let notes: NoteMetadataCandidate[] = [];
    let checked = 0;
    let updated = 0;
    const failed: NoteMetadataCandidate[] = [];
    let failure = '';
    try {
      notes = (interactive ? pendingNoteMetadata[scope] : undefined)
        ?? await backend.noteMetadataCandidates(scope === 'existing');
      noteMetadataProgress.total = notes.length;
      while (checked < notes.length) {
        const batch = notes.slice(checked, checked + NOTE_METADATA_BATCH_SIZE);
        const result = await backend.refreshNoteMetadataBatch(batch, interactive);
        const failedNames = new Set(result.failed);
        failed.push(...batch.filter(([name]) => failedNames.has(name)));
        checked += result.checked;
        updated += result.updated;
        noteMetadataProgress = { checked, total: notes.length, updated, failed: failed.length };
        if (result.error || result.failed.length === batch.length) {
          failure = result.error || result.lastFailure || 'Fragrantica could not check this batch.';
          break;
        }
        if (checked < notes.length) {
          await new Promise<void>((resolve) => setTimeout(resolve, 250));
        }
      }
    } catch (cause) {
      failure = String(cause);
    }

    const remaining = [...notes.slice(checked), ...failed];
    if (interactive) {
      pendingNoteMetadata[scope] = remaining.length ? remaining : undefined;
    }
    try {
      if (updated) {
        noteImages = await backend.listNoteImages();
      }
      if (interactive) {
        success = updated ? `Updated categories for ${updated} ${updated === 1 ? 'note' : 'notes'}.` : '';
        if (remaining.length) {
          const pending = `${remaining.length} ${remaining.length === 1 ? 'note can' : 'notes can'} be retried with the same button.`;
          error = failure ? `${failure} ${pending}` : pending;
        } else if (failure) {
          error = failure;
        } else if (!updated) {
          success = 'Fragrantica returned no category changes.';
        }
      }
    } catch (cause) {
      if (interactive) error = `Categories were saved. Could not reload the Notes library: ${String(cause)}`;
    } finally {
      refreshingNoteMetadata = null;
      noteMetadataProgress = null;
    }
  }
  function showShelf(shelf: Fragrance['shelf'], filter: Fragrance['shelf'] | null = null) {
    brandsMode = false; activeShelf = shelf; collectionFilter = filter; view = 'library'; error = ''; success = '';
    accordRequestVersion += 1; fragranceAccordsLoading = false; void closeNavigation();
  }
  function showDashboard() { view = 'dashboard'; brandsMode = false; error = ''; success = ''; void closeNavigation(); }
  function backFromEditor() {
    if (brandsMode) view = 'library';
    else showShelf(fragrance.shelf);
  }
  function backFromDetail() {
    if (detailOrigin === 'dashboard') showDashboard();
    else if (detailOrigin === 'lists') view = 'lists';
    else if (detailOrigin === 'note-detail') {
      view = 'note-detail';
      void focusNoteHeading();
    }
    else if (detailOrigin === 'finder') {
      view = 'finder';
      void tick().then(() => {
        if (view === 'finder') {
          (document.getElementById(`finder-result-${selectedId}`) ?? document.getElementById('finder-title'))?.focus({ preventScroll: true });
        }
      });
    }
    else view = 'library';
  }
  function showBrands() { brandsMode = true; collectionFilter = null; view = 'library'; error = ''; success = ''; void closeNavigation(); }
  function showNotes() { view = 'notes'; error = ''; success = ''; void closeNavigation(); }
  async function showFinder() {
    finderOpened = true;
    view = 'finder'; error = ''; success = '';
    await closeNavigation();
    await tick();
    if (view === 'finder') document.getElementById('finder-title')?.focus({ preventScroll: true });
  }
  async function focusNoteHeading() {
    await tick();
    if (view === 'note-detail') document.querySelector<HTMLElement>('[data-note-heading]')?.focus({ preventScroll: true });
  }
  async function loadNoteUsage() {
    const request = ++noteUsageRequest;
    noteUsage = null;
    noteUsageError = '';
    try {
      const usage = await backend.getNoteUsage(selectedNote);
      if (noteUsageRequest === request) noteUsage = usage;
    } catch (cause) {
      if (noteUsageRequest === request) noteUsageError = String(cause) || 'Could not load note relationships.';
    }
  }
  function retryNoteDetail() {
    if (collectionError) void loadCollection();
    if (noteUsageError) void loadNoteUsage();
  }
  function openNote(note: string) {
    noteOrigin = view === 'dashboard' ? 'dashboard' : 'notes';
    selectedNote = note;
    notePairing = '';
    listScrollPositions.delete('note-detail');
    view = 'note-detail';
    void loadNoteUsage();
    void focusNoteHeading();
  }
  async function backToNotes() {
    if (noteOrigin === 'dashboard') {
      showDashboard();
      await tick();
      if (view === 'dashboard') document.getElementById(`dashboard-note-${encodeURIComponent(selectedNote)}`)?.focus();
      return;
    }
    showNotes();
    await tick();
    if (view === 'notes') document.getElementById(`open-note-${encodeURIComponent(selectedNote)}`)?.focus({ preventScroll: true });
  }
  function showReferences() { view = 'references'; error = ''; success = ''; void closeNavigation(); }
  function showSettings() { view = 'settings'; error = ''; success = ''; void closeNavigation(); }
  async function openParfumoLogin() {
    parfumoBusy = true; error = ''; success = '';
    try { await backend.openParfumoLogin(); parfumoLoginOpen = true; }
    catch (e) { error = `Could not open Parfumo: ${String(e)}`; }
    finally { parfumoBusy = false; }
  }
  async function saveParfumoConnection() {
    parfumoBusy = true; error = ''; success = '';
    try {
      parfumoStatus = await backend.saveParfumoSession();
      parfumoLoginOpen = false;
      success = 'Parfumo browser session saved in the system keyring.';
    } catch (e) { error = `Could not save Parfumo session: ${String(e)}`; }
    finally { parfumoBusy = false; }
  }
  async function disconnectParfumo() {
    parfumoBusy = true; error = ''; success = '';
    try {
      await backend.disconnectParfumo();
      parfumoStatus = { connected: false, cookieCount: 0 };
      parfumoLoginOpen = false;
      success = 'Parfumo connection removed.';
    } catch (e) { error = `Could not disconnect Parfumo: ${String(e)}`; }
    finally { parfumoBusy = false; }
  }
  async function resetParfumoBrowser() {
    if (!window.confirm('Clear the embedded Parfumo browser data and close its window?')) return;
    parfumoBusy = true; error = ''; success = '';
    try {
      await backend.resetParfumoBrowser();
      parfumoLoginOpen = false;
      parfumoStatus = { connected: false, cookieCount: 0 };
      success = 'Parfumo browser data cleared. Open Parfumo again to retry.';
    } catch (cause) { error = `Could not reset Parfumo browser: ${String(cause)}`; }
    finally { parfumoBusy = false; }
  }
  function startNew() {
    fragrance = { ...blank(), shelf: activeShelf };
    importedFragranceNotes = [];
    editorVersion += 1;
    void closeNavigation();
    view = 'form'; error = ''; success = '';
  }
  async function loadFragranceAccords(fragranceId: number) {
    const version = ++accordRequestVersion;
    fragranceAccords = [];
    fragranceAccordsError = '';
    fragranceAccordsLoading = true;
    try {
      const accords = await backend.getFragranceAccords(fragranceId);
      if (version === accordRequestVersion) fragranceAccords = accords;
    } catch (cause) {
      if (version === accordRequestVersion) fragranceAccordsError = String(cause);
    } finally {
      if (version === accordRequestVersion) fragranceAccordsLoading = false;
    }
  }
  function openDetail(item: Fragrance) {
    detailOrigin = view === 'lists' || view === 'dashboard' || view === 'note-detail' || view === 'finder' ? view : 'library';
    selectedId = item.id ?? null; view = 'detail'; error = ''; success = '';
    fragranceAccords = [];
    fragranceAccordsError = '';
    if (item.id !== undefined) void loadFragranceAccords(item.id);
  }
  function startEdit(item: Fragrance) {
    fragrance = { ...item, ratings: { ...blank().ratings, ...item.ratings }, topNotes: [...item.topNotes], heartNotes: [...item.heartNotes], baseNotes: [...item.baseNotes] };
    importedFragranceNotes = [];
    editorVersion += 1;
    view = 'form'; error = ''; success = '';
  }
  async function changeFragrancePicture(item: Fragrance, imageUrl: string) {
    const current = entries.find((entry) => entry.id === item.id);
    if (!current) throw new Error('This fragrance is no longer in your collection.');
    const updated = { ...current, imageUrl };
    const dates = await backend.updateFragrance(updated);
    updateFragranceLocally({ ...updated, ...dates });
    error = '';
    success = `Picture updated for ${current.name}.`;
  }
  async function remove(item: Fragrance) {
    if (item.id === undefined || !window.confirm(`Are you sure you want to delete "${item.name}"?`)) return;
    error = ''; success = '';
    try {
      await backend.deleteFragrance(item.id);
      entries = entries.filter((entry) => entry.id !== item.id);
      success = `${item.name} was deleted.`;
      try { noteImages = await backend.listNoteImages(); }
      catch (cause) { error = `Fragrance deleted. Could not reload the Notes library: ${String(cause)}`; }
    } catch (e) { error = String(e); }
  }
  async function save() {
    if (saving) return;
    error = ''; success = '';
    if (!fragrance.name.trim() || !fragrance.brand.trim()) {
      error = 'A fragrance name and brand are required.'; return;
    }
    saving = true;
    try {
      fragrance.bottleRating = overallRating(fragrance.ratings) ?? fragrance.bottleRating;
      const wasEditing = fragrance.id !== undefined;
      const saved = fragrance.id === undefined
        ? await backend.saveFragrance(fragrance, importedFragranceNotes)
        : await backend.updateFragrance(fragrance, importedFragranceNotes);
      updateFragranceLocally(normalizedFragrance({ ...fragrance, ...saved }));
      const savedShelf = fragrance.shelf; fragrance = blank(); activeShelf = savedShelf;
      view = 'library'; success = wasEditing ? 'Fragrance updated.' : 'Fragrance saved to your collection.';
      importedFragranceNotes = [];
      try { noteImages = await backend.listNoteImages(); }
      catch (cause) { error = `Fragrance saved. Could not reload the Notes library: ${String(cause)}`; }
    } catch (e) { error = String(e); }
    finally { saving = false; }
  }
</script>

<svelte:head>
  <title>Scentkeep: Fragrance collection</title>
  <meta name="description" content="A personal fragrance catalogue" />
</svelte:head>

<style>
  .image-context-actions {
    position: fixed;
    right: auto;
    z-index: 120;
    box-sizing: border-box;
    width: 160px;
  }

  .image-copy-status {
    right: auto;
    left: var(--space-md);
  }
</style>

<svelte:window onkeydown={handleNavigationKeys} onresize={() => closeImageMenu()} />
<svelte:document
  onvisibilitychange={syncBackgroundVisibility}
  oncontextmenu={openImageMenu}
  onpointerdown={(event) => { if (event.target !== imageMenuButton) closeImageMenu(); }}
  onkeydown={(event) => {
    if (imageMenu && event.key === 'Escape') {
      event.preventDefault();
      closeImageMenu(true);
    }
  }}
/>

{#if imageMenu}
  {@const id = imageMenu.id}
  <div class="card-dropdown image-context-actions" style:left={`min(${imageMenu.x}px, calc(100vw - 166px))`} style:top={`min(${imageMenu.y}px, calc(100vh - 58px))`}>
    <button bind:this={imageMenuButton} type="button" onclick={() => copyFragranceImage(id)} onblur={() => closeImageMenu()}>Copy image</button>
  </div>
{/if}
{#if imageCopyFeedback}
  <div class="background-task image-copy-status" role={imageCopyFeedback.failed ? 'alert' : 'status'}>{imageCopyFeedback.text}</div>
{/if}

<svg class="glass-filter-definitions" width="0" height="0" aria-hidden="true">
  <defs bind:this={glassDefinitions}></defs>
</svg>

<div class="app-shell" class:sidebar-collapsed={sidebarCollapsed} class:mobile-sidebar-open={mobileSidebarOpen}>
  <div class="glass-atmosphere" class:paused={backgroundPaused} aria-hidden="true">
    <div class="glass-blob glass-blob-accent"></div>
    <div class="glass-blob glass-blob-cool"></div>
    <div class="glass-blob glass-blob-warm"></div>
  </div>
  {#if showBackupProgress}
    <div class="background-task" role="status"><span class="save-spinner" aria-hidden="true"></span>Backing up in the background…</div>
  {:else if backupStatus.state === 'error'}
    <div class="background-task backup-task-error" role="alert"><span>Backup failed: {backupStatus.error}</span><button type="button" onclick={() => backend.retryBackup().catch((cause) => error = String(cause))}>Retry</button></div>
  {:else if visibleBackendTask}
    <div class="background-task" role="status"><span class="save-spinner" aria-hidden="true"></span>{visibleBackendTask}</div>
  {/if}
  {#if mobileSidebarOpen}
    <button class="navigation-scrim" type="button" aria-label="Close navigation" tabindex="-1" onclick={closeNavigation}></button>
  {/if}
  <aside id="main-navigation" class="sidebar" role={mobileSidebarOpen ? "dialog" : undefined} aria-modal={mobileSidebarOpen || undefined} aria-label="Main navigation">
    <button class="drawer-close" type="button" aria-label="Close navigation" bind:this={drawerCloseButton} onclick={closeNavigation}><NavIcon name="back" /></button>
    <div class="brand-mark"><img class="brand-icon" src="/aroma.svg" alt="" /><span>Scentkeep<small>The fragrance journal</small></span></div>
    <button title="Dashboard" aria-current={view === 'dashboard' ? 'page' : undefined} class:active={view === 'dashboard'} class="nav-link" onclick={showDashboard}><span class="nav-icon"><NavIcon name="grid" size={18} /></span><span class="nav-text">Dashboard</span></button>
    {#each ['Collection', 'Wishlist', 'Empties'] as shelf}
      <button title={shelf} aria-current={view === 'library' && !brandsMode && activeShelf === shelf ? 'page' : undefined} class:active={view === 'library' && !brandsMode && activeShelf === shelf} class="nav-link" onclick={() => showShelf(shelf as typeof activeShelf)}><span class="nav-icon"><NavIcon name={shelf === 'Wishlist' ? 'wishlist' : shelf === 'Collection' ? 'collection' : 'empties'} size={18} /></span><span class="nav-text">{shelf}</span>{#if !collectionLoading && !collectionError}<em>{entries.filter((item) => item.shelf === shelf).length}</em>{/if}</button>
    {/each}
    <button title="Custom lists" aria-current={view === 'lists' ? 'page' : undefined} class:active={view === 'lists'} class="nav-link" onclick={() => { selectedList = ''; view = 'lists'; void closeNavigation(); }}><span class="nav-icon"><NavIcon name="library" size={18} /></span><span class="nav-text">Custom lists</span></button>
    <button title="Brands" aria-current={view === 'library' && brandsMode ? 'page' : undefined} class:active={view === 'library' && brandsMode} class="nav-link" onclick={showBrands}><span class="nav-icon"><NavIcon name="library" size={18} /></span><span class="nav-text">Brands</span></button>
    <button title="Perfume notes" aria-current={inNotes ? 'page' : undefined} class:active={inNotes} class="nav-link" onclick={showNotes}><span class="nav-icon"><NavIcon name="notes" size={18} /></span><span class="nav-text">Perfume notes</span><em>{allNotes.length}</em></button>
    <button title="Fragrance Finder" aria-current={view === 'finder' ? 'page' : undefined} class:active={view === 'finder' || (view === 'detail' && detailOrigin === 'finder')} class="nav-link" onclick={showFinder}><span class="nav-icon"><NavIcon name="search" size={18} /></span><span class="nav-text">Fragrance Finder</span></button>
    <button title="References" aria-current={view === 'references' ? 'page' : undefined} class:active={view === 'references'} class="nav-link" onclick={showReferences}><span class="nav-icon"><NavIcon name="link" size={18} /></span><span class="nav-text">References</span></button>
    <button title="Add fragrance" aria-current={view === 'form' && fragrance.id === undefined ? 'page' : undefined} class:active={view === 'form' && fragrance.id === undefined} class="nav-link nav-link-add" onclick={startNew}><span class="nav-icon"><NavIcon name="add" size={18} /></span><span class="nav-text">Add fragrance</span></button>
    <button title="Settings" aria-current={view === 'settings' ? 'page' : undefined} class:active={view === 'settings'} class="nav-link" bind:this={lastNavigationButton} onclick={showSettings}><span class="nav-icon"><NavIcon name="settings" size={18} /></span><span class="nav-text">Settings</span></button>
    <button class="sidebar-toggle" type="button" aria-label={sidebarCollapsed ? "Expand sidebar" : "Collapse sidebar"} aria-expanded={!sidebarCollapsed} onclick={() => sidebarCollapsed = !sidebarCollapsed}><NavIcon name={sidebarCollapsed ? 'forward' : 'back'} /></button>
  </aside>

  <main inert={mobileSidebarOpen}>
    <header class="topbar">
      <div class="topbar-inner">
        <button class="mobile-menu" type="button" aria-label="Toggle navigation" aria-controls="main-navigation" aria-expanded={mobileSidebarOpen} bind:this={mobileMenuButton} onclick={openNavigation}><NavIcon name="menu" /></button>
        {#if view !== 'library' && view !== 'dashboard'}
          {@const back = view === 'detail' ? { label: detailBackLabel, action: backFromDetail }
            : view === 'note-detail' ? { label: noteBackLabel, action: backToNotes }
            : view === 'form' ? { label: `Back to ${editorParentLabel.toLowerCase()}`, action: backFromEditor }
            : view === 'lists' && selectedList ? { label: 'Back to custom lists', action: () => selectedList = '' }
            : { label: 'Back to dashboard', action: showDashboard }}
          <button class="top-back" type="button" aria-label={back.label} onclick={back.action}><NavIcon name="back" /></button>
        {/if}
        <nav class="breadcrumb" aria-label="Breadcrumb">
          {#if view === 'dashboard'}
            <span aria-current="page">Dashboard</span>
          {:else if view === 'library'}
            <span aria-current="page">{brandsMode ? 'Brands' : activeShelf}</span>
          {:else if view === 'form' || view === 'detail'}
            {@const parent = view === 'detail' ? detailOriginLabel : editorParentLabel}
            <button type="button" title={parent} onclick={view === 'detail' ? backFromDetail : backFromEditor}>{parent}</button>
            <span aria-hidden="true">/</span>
            <span aria-current="page">{view === 'form' ? (fragrance.id === undefined ? 'Add fragrance' : 'Edit fragrance') : (selectedFragrance?.name ?? 'Fragrance')}</span>
          {:else if view === 'note-detail'}
            <button type="button" onclick={backToNotes}>{noteOrigin === 'dashboard' ? 'Dashboard' : 'Perfume notes'}</button>
            <span aria-hidden="true">/</span>
            <span aria-current="page">{selectedNote}</span>
          {:else if view === 'lists'}
            {#if selectedList}
              <button type="button" onclick={() => selectedList = ''}>Custom lists</button>
              <span aria-hidden="true">/</span>
            {/if}
            <span aria-current="page">{selectedList || 'Custom lists'}</span>
          {:else}
            <span aria-current="page">{view === 'finder' ? 'Fragrance Finder' : view === 'references' ? 'References' : view === 'settings' ? 'Settings' : 'Perfume notes'}</span>
          {/if}
        </nav>
        <div class="top-actions">
          <button class="update-check" aria-label={checkingUpdate ? 'Checking for updates' : 'Check for updates'} title={checkingUpdate ? 'Checking for updates' : 'Check for updates'} onclick={() => checkForUpdates()} disabled={!updateSupportReady || checkingUpdate || installingUpdate}><NavIcon name="refresh" size={18} />{checkingUpdate ? 'Checking…' : 'Check for updates'}</button>
          <span class="local-badge" title="Saved locally"><span class="local-text">Saved locally</span></span>
          <button class="avatar profile-avatar" type="button" aria-label="Edit profile" title="Edit profile" onclick={editProfile}>{#if profilePicture}<img src={profilePicture} alt="" />{:else}{profileName.trim().charAt(0).toUpperCase() || 'S'}{/if}</button>
        </div>
      </div>
    </header>
    {#if updateMessage}
      <div class="update-notice" role="status"><span>{updateMessage}</span>{#if availableUpdate && !installingUpdate}{#if canInstallUpdate}<button onclick={installUpdate}>Update and restart</button>{:else}<button onclick={() => openUrl('https://github.com/reaperhound/scentkeep/releases/latest')}>Open release page</button>{/if}{/if}</div>
    {/if}
    {#if view === 'dashboard'}
      <DashboardScreen {entries} {noteImages} {noteLibraryLoading} {noteLibraryError} {accordIndex} {accordIndexLoading} {accordIndexError}
        loading={collectionLoading} {collectionError} {error} onRetry={loadCollection} onRetryNotes={loadNoteLibrary} onRetryAccords={retryAccordIndex}
        onAdd={() => { activeShelf = 'Collection'; startNew(); }} onShelf={showShelf} onOpen={openDetail} onOpenNote={openNote} onBrands={showBrands} onNotes={showNotes} onSettings={showSettings} />
    {:else if view === 'form'}
      {#key editorVersion}<EditorScreen bind:fragrance bind:importedNotes={importedFragranceNotes} {entries} noteNames={allNotes} {parfumoStatus} {error} {saving} onSave={save} />{/key}
    {:else if view === 'detail' && selectedFragrance}
      <DetailsScreen backLabel={detailBackLabel} fragrance={selectedFragrance} {noteImages} accords={fragranceAccords} accordsLoading={fragranceAccordsLoading} accordsError={fragranceAccordsError} onBack={backFromDetail} onEdit={() => startEdit(selectedFragrance)} onChangePriority={changeFragrancePriority} onCopyImage={canCopyImage ? copyFragranceImage : undefined} />
    {:else if view === 'note-detail'}
      <NoteDetailScreen note={selectedNote} info={noteImagesByName.get(selectedNote.toLocaleLowerCase())} {entries} usage={noteUsage}
        loadError={noteUsageError || collectionError} loading={collectionLoading} bind:pairing={notePairing}
        backLabel={noteBackLabel} onBack={backToNotes} onRetry={retryNoteDetail} onOpenFragrance={openDetail} />
    {:else if view === 'notes'}
      <NotesScreen
        notes={allNotes} {visibleNotes} {pagedNotes} notesByName={noteImagesByName}
        {notesNeedingReview} bind:notesNeedReviewOnly
        page={currentNotePage} pageCount={notePageCount} pageSize={LIST_PAGE_SIZE}
        bind:search={noteSearch} bind:sort={noteSort} bind:newNoteName results={parfumoNotes}
        bind:resultsOpen={parfumoResultsOpen} bind:highlightedResult={highlightedParfumoIndex}
        searching={searchingParfumoNotes} searchError={parfumoNoteError} savingResult={savingParfumoNote} status={parfumoStatus}
        bind:editingNote bind:editedNoteName savingImage={savingNoteImage} bind:imageDrafts={noteImageDrafts}
        bind:editingCategories={editingNoteCategories} bind:categoryDraft={noteCategoryDraft}
        refreshingMetadata={refreshingNoteMetadata} metadataProgress={noteMetadataProgress} {success} {error} {csvReport} {csvBusy} bind:listElement={noteListElement}
        onImport={(event) => importCsv(event, 'notes')} onExport={() => exportCsv('notes')} onCreate={createNote}
        onResultKeydown={handleParfumoNoteKeydown} onSelectResult={selectParfumoNote} onRefreshMetadata={refreshNoteMetadata}
        onStartFragrance={startNew} onRename={renameNote} onDelete={deleteNote} onSaveCategories={saveNoteCategories}
        onSetImage={setNoteImage} onRemoveImage={removeNoteImage} onChangePage={changeNotePage} onOpenNote={openNote}
      />
    {:else if view === 'references'}
      {#key restoreVersion}<ReferencesScreen />{/key}
    {:else if view === 'lists'}
      {#key restoreVersion}<ListsScreen {entries} bind:selected={selectedList} onOpen={openDetail} />{/key}
    {:else if view === 'settings'}
      <SettingsScreen
        {success} {error} {backupFolder} {choosingBackupFolder} {webdavBackup}
        bind:webdavUrl bind:webdavUsername bind:webdavPassword {webdavBusy}
        {parfumoStatus} {parfumoLoginOpen} {parfumoBusy}
        onChooseFolder={chooseBackupFolder} onSaveWebdav={saveWebdavBackup} onDisconnectWebdav={disconnectWebdavBackup}
        onOpenParfumo={openParfumoLogin} onSaveParfumo={saveParfumoConnection}
        onDisconnectParfumo={disconnectParfumo} onResetParfumo={resetParfumoBrowser}
      />
    {/if}
    {#if finderOpened}
      <div hidden={view !== 'finder'}>
        <FragranceFinderScreen {entries} accords={accordIndex} accordLoading={accordIndexLoading} accordError={accordIndexError}
          loading={collectionLoading} loadError={collectionError} onRetry={loadCollection} onRetryAccords={retryAccordIndex} onOpen={openDetail} />
      </div>
    {/if}
    <div hidden={view !== 'library'}>
      <CollectionScreen
        {entries} {activeShelf} {brandsMode} bind:filterShelf={collectionFilter} {collectionLoading} {collectionError} onRetry={loadCollection} {success} {error} {csvReport} {csvBusy} {webdavBackup} webdavSyncing={webdavSyncing || webdavBusy || backupStatus.state === 'running' || backupStatus.state === 'queued'}
        onSync={() => syncFromWebdav()} onImport={(event) => importCsv(event, 'fragrances')} onExport={() => exportCsv('fragrances')}
        onAdd={startNew} onOpen={openDetail} onEdit={startEdit} onDelete={remove} onChangePriority={changeFragrancePriority} onChangePicture={changeFragrancePicture} onCopyImage={canCopyImage ? copyFragranceImage : undefined}
      />
    </div>
  </main>
</div>

<AppDialogs
  bind:profileOpen={profileDialogOpen}
  bind:profileName={draftProfileName}
  bind:profilePicture={draftProfilePicture}
  bind:profilePictureUrl
  bind:backupOpen={backupDialogOpen}
  {backupFolder}
  {choosingBackupFolder}
  backupError={error}
  bind:closeBackupOpen={closeBackupDialogOpen}
  onSaveProfile={saveProfile}
  onChooseBackupFolder={chooseBackupFolder}
  onShowWebdav={() => { backupDialogOpen = false; view = 'settings'; }}
  onCloseWithPendingBackup={closeWithPendingBackup}
/>
