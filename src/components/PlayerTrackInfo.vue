<script setup lang="ts">
import { computed } from "vue";
import { useAudioStore } from "@/stores/audio";
import { Music, ListMusic, ChevronDown } from "lucide-vue-next";
import { formatDuration } from "@/lib/utils";

const store = useAudioStore();

const latest = computed(() => store.latestProgress);

const progressText = computed(() =>
    latest.value
        ? `${formatDuration(latest.value.position_ms)} / ${formatDuration(latest.value.duration_ms)}`
        : "Ready",
);

const toggleQueue = () => {
    store.isQueueExpanded = !store.isQueueExpanded;
};
</script>

<template>
    <div class="flex items-center gap-4 w-[30%] min-w-0">
        <button
            type="button"
            class="w-12 h-12 bg-accent/50 rounded-md flex items-center justify-center flex-shrink-0 overflow-hidden relative group cursor-pointer"
            aria-label="Toggle active sounds"
            @click="toggleQueue"
        >
            <Music v-if="!latest" class="text-muted-foreground" />
            <div
                v-else
                class="w-full h-full bg-primary/20 flex items-center justify-center"
            >
                <Music
                    :size="20"
                    class="text-primary"
                    :class="{
                        'animate-pulse': !latest.is_paused,
                    }"
                />
            </div>
            <div
                class="absolute inset-0 bg-black/40 flex items-center justify-center opacity-0 group-hover:opacity-100 transition-opacity text-white"
            >
                <ChevronDown v-if="store.isQueueExpanded" :size="20" />
                <ListMusic v-else :size="20" />
            </div>
        </button>
        <div class="min-w-0 flex-1">
            <button
                type="button"
                class="block w-full text-left text-sm font-semibold truncate cursor-pointer hover:underline text-slate-950 dark:text-white"
                @click="toggleQueue"
            >
                {{ latest?.name || "No sound playing" }}
            </button>
            <div
                class="text-[10px] text-muted-foreground uppercase tracking-wider font-bold tabular-nums"
            >
                {{ progressText }}
            </div>
        </div>
    </div>
</template>
