import { base } from '$app/paths';
import { SPRITE_DATA } from 'button-sounds';

const sound = 'hi75-soft';
const options = { volume: 0.5 };

/** Add audio without changing the controls or their event handlers. */
export function installButtonSounds() {
  // Resume synchronously inside the user gesture. The library's asynchronous
  // Howler import can lose the activation required by desktop webviews.
  let context: AudioContext | null = null;
  let buffer: Promise<AudioBuffer> | null = null;
  let disposed = false;
  let reportedError = false;

  function reportError(error: unknown) {
    if (disposed || reportedError) return;
    reportedError = true;
    console.warn('[button-sounds] Audio playback failed:', error);
  }

  function prepareAudio() {
    if (!context) {
      context = new AudioContext();
      const audioContext = context;
      buffer = fetch(`${base}/sounds/${sound}.mp3`)
        .then((response) => {
          if (!response.ok) throw new Error(`Sound request failed: ${response.status}`);
          return response.arrayBuffer();
        })
        .then((data) => audioContext.decodeAudioData(data));
      void buffer.catch(reportError);
    }
    return context;
  }

  function play(variant: 'down' | 'up') {
    if (disposed) return;
    try {
      const audioContext = prepareAudio();
      // Do not defer resume() until fetching/decoding or an import completes.
      const resumed = audioContext.resume();
      void Promise.all([resumed, buffer!]).then(([, audioBuffer]) => {
        if (disposed) return;
        const samples = Object.entries(SPRITE_DATA[sound])
          .filter(([name]) => name.startsWith(variant));
        const [, [offset, duration]] = samples[Math.floor(Math.random() * samples.length)];
        const source = audioContext.createBufferSource();
        const gain = audioContext.createGain();
        source.buffer = audioBuffer;
        gain.gain.value = options.volume;
        source.connect(gain).connect(audioContext.destination);
        source.onended = () => {
          source.disconnect();
          gain.disconnect();
        };
        source.start(0, offset / 1000, duration / 1000);
      }).catch(reportError);
    } catch (error) {
      reportError(error);
    }
  }

  // Fetch and decode ahead of the first interaction, even while audio is suspended.
  try {
    prepareAudio();
  } catch (error) {
    reportError(error);
  }
  const controller = new AbortController();
  const listenerOptions = { capture: true, signal: controller.signal };
  let activePointer: number | null = null;

  function enabledButton(event: Event) {
    const target = event.target;
    const button = target instanceof Element ? target.closest('button, [role="button"], input[type="button"], input[type="submit"], input[type="reset"]') : null;
    return button && !button.matches(':disabled, [aria-disabled="true"]') && !button.closest('[inert]');
  }

  function finishPress() {
    if (activePointer === null) return;
    activePointer = null;
    play('up');
  }

  document.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || !event.isPrimary || !enabledButton(event)) return;
    finishPress();
    activePointer = event.pointerId;
    play('down');
  }, listenerOptions);

  // Listen globally so releasing outside the original button still pairs the sounds.
  for (const type of ['pointerup', 'pointercancel'] as const) {
    window.addEventListener(type, (event) => {
      if (event.pointerId === activePointer) finishPress();
    }, listenerOptions);
  }
  window.addEventListener('blur', finishPress, listenerOptions);

  // Keyboard and assistive-technology activations have no pointer events.
  document.addEventListener('click', (event) => {
    if (!event.isTrusted || event.detail !== 0 || !enabledButton(event)) return;
    play('down');
    play('up');
  }, listenerOptions);

  return () => {
    disposed = true;
    controller.abort();
    void context?.close().catch(() => {});
  };
}
