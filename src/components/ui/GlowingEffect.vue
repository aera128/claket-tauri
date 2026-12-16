<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from "vue";
import { cn } from "@/lib/utils";
import {
  useSharedLayoutChange,
  useSharedPointerMove,
} from "@/composables/useSharedPointer";

interface GlowingEffectProps {
  blur?: number;
  inactiveZone?: number;
  proximity?: number;
  spread?: number;
  variant?: "default" | "white";
  glow?: boolean;
  className?: string;
  disabled?: boolean;
  movementDuration?: number;
  borderWidth?: number;
}

const props = withDefaults(defineProps<GlowingEffectProps>(), {
  blur: 0,
  inactiveZone: 0.7,
  proximity: 0,
  spread: 20,
  variant: "default",
  glow: false,
  movementDuration: 2,
  borderWidth: 1,
  disabled: false,
});

const containerRef = ref<HTMLDivElement | null>(null);

let rect: DOMRect | null = null;
let resizeObserver: ResizeObserver | null = null;
let unsubscribePointer: (() => void) | null = null;
let unsubscribeLayout: (() => void) | null = null;
let isActive = false;
let currentAngle = 0;

const updateRect = () => {
  if (containerRef.value) {
    rect = containerRef.value.getBoundingClientRect();
  }
};

const applyPointer = (mouseX: number, mouseY: number) => {
  const element = containerRef.value;
  if (!element || !rect) return;

  const { left, top, width, height } = rect;
  const centerX = left + width * 0.5;
  const centerY = top + height * 0.5;
  const distanceFromCenter = Math.hypot(mouseX - centerX, mouseY - centerY);
  const inactiveRadius = 0.5 * Math.min(width, height) * props.inactiveZone;

  if (distanceFromCenter < inactiveRadius) {
    if (isActive) {
      isActive = false;
      element.style.setProperty("--active", "0");
    }
    return;
  }

  const inProximity =
    mouseX > left - props.proximity &&
    mouseX < left + width + props.proximity &&
    mouseY > top - props.proximity &&
    mouseY < top + height + props.proximity;

  if (!inProximity) {
    if (isActive) {
      isActive = false;
      element.style.setProperty("--active", "0");
    }
    return;
  }

  if (!isActive) {
    isActive = true;
    element.style.setProperty("--active", "1");
  }

  const targetAngle =
    (180 * Math.atan2(mouseY - centerY, mouseX - centerX)) / Math.PI + 90;
  const angleDiff = ((targetAngle - currentAngle + 180) % 360) - 180;
  const nextAngle = currentAngle + angleDiff;

  if (Math.abs(nextAngle - currentAngle) > 0.1) {
    currentAngle = nextAngle;
    element.style.setProperty("--start", String(currentAngle));
  }
};

const handleLayoutChange = () => {
  updateRect();
};

onMounted(() => {
  updateRect();
  unsubscribePointer = useSharedPointerMove(applyPointer);
  unsubscribeLayout = useSharedLayoutChange(handleLayoutChange);

  if (containerRef.value && typeof ResizeObserver !== "undefined") {
    resizeObserver = new ResizeObserver(updateRect);
    resizeObserver.observe(containerRef.value);
  }
});

onUnmounted(() => {
  unsubscribePointer?.();
  unsubscribeLayout?.();
  resizeObserver?.disconnect();
  resizeObserver = null;
});

watch(
  () => props.disabled,
  (isDisabled) => {
    if (isDisabled && containerRef.value) {
      isActive = false;
      containerRef.value.style.setProperty("--active", "0");
    }
  },
);
</script>

<template>
  <div
    v-if="glow || disabled"
    :class="
      cn(
        'pointer-events-none absolute -inset-px rounded-[inherit] border opacity-0 transition-opacity',
        glow && 'opacity-100',
        variant === 'white' && 'border-white',
        disabled && 'block',
      )
    "
  />
  <div
    ref="containerRef"
    :style="{
      '--blur': `${blur}px`,
      '--spread': spread,
      '--active': '0',
      '--movement-duration': `${movementDuration}s`,
      '--glowingeffect-border-width': `${borderWidth}px`,
      '--repeating-conic-gradient-times': '5',
      '--gradient':
        variant === 'white'
          ? `repeating-conic-gradient(from 236.84deg at 50% 50%, #000, #000 calc(25% / var(--repeating-conic-gradient-times)))`
          : `radial-gradient(circle, #dd7bbb 10%, #dd7bbb00 20%),
             radial-gradient(circle at 40% 40%, #d79f1e 5%, #d79f1e00 15%),
             radial-gradient(circle at 60% 60%, #5a922c 10%, #5a922c00 20%), 
             radial-gradient(circle at 40% 60%, #4c7894 10%, #4c789400 20%),
             repeating-conic-gradient(
               from 236.84deg at 50% 50%,
               #dd7bbb 0%,
               #d79f1e calc(25% / var(--repeating-conic-gradient-times)),
               #5a922c calc(50% / var(--repeating-conic-gradient-times)), 
               #4c7894 calc(75% / var(--repeating-conic-gradient-times)),
               #dd7bbb calc(100% / var(--repeating-conic-gradient-times))
             )`,
    }"
    :class="
      cn(
        'glow-surface pointer-events-none absolute inset-0 rounded-[inherit] opacity-100 transition-opacity',
        glow && 'opacity-100',
        blur > 0 && 'blur-[var(--blur)]',
        className,
        disabled && 'hidden',
      )
    "
  >
    <div
      :class="
        cn(
          'glow',
          'rounded-[inherit]',
          `after:content-[''] after:rounded-[inherit] after:absolute after:inset-[calc(-1*var(--glowingeffect-border-width))]`,
          'after:[border:var(--glowingeffect-border-width)_solid_transparent]',
          'after:[background:var(--gradient)] after:[background-attachment:fixed]',
          'after:opacity-[var(--active)] after:transition-opacity after:duration-300',
          'after:[mask-clip:padding-box,border-box]',
          'after:[mask-composite:intersect]',
          'after:[mask-image:linear-gradient(#0000,#0000),conic-gradient(from_calc((var(--start)-var(--spread))*1deg),#00000000_0deg,#fff,#00000000_calc(var(--spread)*2deg))]',
        )
      "
    />
  </div>
</template>

<style scoped>
/* Ensure the pseudo-element takes up space */
.glow {
  width: 100%;
  height: 100%;
  position: relative;
}

.glow-surface {
  transition-property: --start;
  transition-duration: var(--movement-duration, 2s);
  transition-timing-function: cubic-bezier(0.16, 1, 0.3, 1);
}
</style>
