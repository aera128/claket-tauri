<script setup lang="ts">
import { computed } from "vue";
import { useAudioStore } from "@/stores/audio";

const store = useAudioStore();

interface VuSegment {
    colorClass: string;
    style: { opacity: number; boxShadow: string };
}

const segments = computed<VuSegment[]>(() => {
    const total = store.isVUMeterExpanded ? 48 : 12;
    const peak = store.masterLevels.peak;
    // Power scale (0.5) to ensure signal actually reaches the top segments
    const normalized = peak > 0 ? Math.pow(peak, 0.5) : 0;
    const glowEnabled = !store.reducedMotion;

    return Array.from({ length: total }, (_, index) => {
        const position = (index + 1) / total;
        let colorClass = "text-emerald-500 bg-emerald-500";
        if (position > 0.9) {
            colorClass = "text-red-500 bg-red-500";
        } else if (position > 0.7) {
            colorClass = "text-yellow-400 bg-yellow-400";
        }

        const active = normalized > index / total;
        return {
            colorClass,
            style: {
                opacity: active ? 1 : 0.1,
                boxShadow:
                    active && glowEnabled ? "0 0 6px currentColor" : "none",
            },
        };
    });
});

const toggleExpanded = () => {
    store.isVUMeterExpanded = !store.isVUMeterExpanded;
};
</script>

<template>
    <div class="relative flex items-center h-full">
        <div
            class="flex flex-col-reverse gap-[1px] px-[1px] py-[2px] bg-black/20 dark:bg-black/40 rounded-sm border border-border/30 cursor-pointer transition-all duration-300 hover:scale-105 active:scale-95 group relative z-50"
            :class="
                store.isVUMeterExpanded
                    ? 'h-56 w-8 -translate-y-24 shadow-2xl bg-card/95 backdrop-blur-md ring-1 ring-white/10'
                    : 'h-10 w-4'
            "
            role="button"
            tabindex="0"
            :aria-expanded="store.isVUMeterExpanded"
            aria-label="Toggle VU meter"
            title="Click to expand VU Meter"
            @click="toggleExpanded"
            @keydown.enter.prevent="toggleExpanded"
            @keydown.space.prevent="toggleExpanded"
        >
            <div
                v-for="(segment, index) in segments"
                :key="index"
                class="w-full rounded-[1px] transition-all duration-75 flex-1"
                :class="segment.colorClass"
                :style="segment.style"
            ></div>

            <!-- Scale labels when expanded -->
            <div
                v-if="store.isVUMeterExpanded"
                class="absolute -left-7 inset-y-0 flex flex-col justify-between text-[7px] font-mono text-muted-foreground py-1 pointer-events-none items-end pr-1"
            >
                <span class="text-red-500 font-bold">0</span>
                <span>-3</span>
                <span>-6</span>
                <span>-12</span>
                <span>-18</span>
                <span>-24</span>
                <span>-36</span>
                <span>-48</span>
            </div>
        </div>
    </div>
</template>
