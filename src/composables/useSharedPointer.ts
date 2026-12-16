type PointerHandler = (x: number, y: number) => void;
type LayoutHandler = () => void;

const pointerHandlers = new Set<PointerHandler>();
const layoutHandlers = new Set<LayoutHandler>();

let listening = false;
let pointerFrame = 0;
let pointerX = 0;
let pointerY = 0;
let pointerActive = false;

function flushPointer() {
  pointerFrame = 0;
  if (!pointerActive) return;
  pointerActive = false;
  for (const handler of pointerHandlers) {
    handler(pointerX, pointerY);
  }
}

function onPointerMove(e: PointerEvent) {
  pointerX = e.clientX;
  pointerY = e.clientY;
  pointerActive = true;
  if (!pointerFrame) {
    pointerFrame = requestAnimationFrame(flushPointer);
  }
}

function onLayoutChange() {
  for (const handler of layoutHandlers) {
    handler();
  }
}

function startListening() {
  if (listening) return;
  listening = true;
  window.addEventListener("pointermove", onPointerMove, { passive: true });
  window.addEventListener("scroll", onLayoutChange, {
    passive: true,
    capture: true,
  });
  window.addEventListener("resize", onLayoutChange, { passive: true });
}

function stopListeningIfIdle() {
  if (!listening || pointerHandlers.size > 0 || layoutHandlers.size > 0) {
    return;
  }
  listening = false;
  window.removeEventListener("pointermove", onPointerMove);
  window.removeEventListener("scroll", onLayoutChange, { capture: true });
  window.removeEventListener("resize", onLayoutChange);
  if (pointerFrame) {
    cancelAnimationFrame(pointerFrame);
    pointerFrame = 0;
  }
  pointerActive = false;
}

/**
 * Subscribes to pointer moves through a single shared passive listener and
 * one shared rAF batch for every subscriber.
 */
export function useSharedPointerMove(handler: PointerHandler): () => void {
  pointerHandlers.add(handler);
  startListening();
  return () => {
    pointerHandlers.delete(handler);
    stopListeningIfIdle();
  };
}

/**
 * Subscribes to scroll and resize events through a single shared listener.
 */
export function useSharedLayoutChange(handler: LayoutHandler): () => void {
  layoutHandlers.add(handler);
  startListening();
  return () => {
    layoutHandlers.delete(handler);
    stopListeningIfIdle();
  };
}
