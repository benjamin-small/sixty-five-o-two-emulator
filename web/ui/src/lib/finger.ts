function stop(event: TouchEvent) {
  // Where what is left of a folded pane is too long, a finger scrolls along it.
  if (event.cancelable && !(event.currentTarget as Element).closest("[data-long]")) event.preventDefault();
}

/**
 * Say, as a pointer goes down on something, that a finger there drags it. Otherwise the browser
 * takes a finger that still moves as it lifts for a flick, coasts for a second or so, and ignores a tap
 * in that time.
 */
export function dragsNotFlicks(element: Element): void {
  // Adding the same one again does nothing.
  element.addEventListener("touchmove", stop as EventListener, { passive: false });
}
