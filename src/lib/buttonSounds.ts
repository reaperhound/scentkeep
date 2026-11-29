import { base } from '$app/paths';
import { load, press, release, setPath } from 'button-sounds';

const sound = 'hi75-soft';
const options = { volume: 0.25 };

/** Add audio without changing the controls or their event handlers. */
export function installButtonSounds() {
  setPath(`${base}/sounds`);
  load(sound);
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
    release(sound, options);
  }

  document.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || !event.isPrimary || !enabledButton(event)) return;
    finishPress();
    activePointer = event.pointerId;
    press(sound, options);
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
    press(sound, options);
    release(sound, options);
  }, listenerOptions);

  return () => controller.abort();
}
