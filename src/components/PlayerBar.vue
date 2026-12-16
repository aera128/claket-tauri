<script setup lang="ts">
import { useAudioStore } from "@/stores/audio";
import { Button } from "@/components/ui/button";
import { Slider } from "@/components/ui/slider";
import { Trash2, Pause, Play, Square, ListMusic, Music } from "lucide-vue-next";
import PlayerProgress from "@/components/PlayerProgress.vue";
import PlayerTrackInfo from "@/components/PlayerTrackInfo.vue";
import VuMeter from "@/components/VuMeter.vue";

const store = useAudioStore();

const handleMasterVolume = (v: number[]) => {
    const value = v[0];
    if (typeof value === "number") {
        store.setMasterVolume(value);
    }
};
</script>

<template>
    <footer
        class="fixed bottom-0 left-0 right-0 border-t bg-card/80 z-40 text-slate-950 dark:text-white"
        :class="{ 'backdrop-blur-xl': !store.reducedMotion }"
    >
        <PlayerProgress />

        <div
            class="max-w-[1400px] mx-auto px-6 h-20 flex items-center justify-between gap-4"
        >
            <PlayerTrackInfo />

            <div class="flex flex-col items-center gap-1 flex-1">
                <div class="flex items-center gap-4">
                    <Button
                        variant="ghost"
                        size="icon"
                        class="hover:text-primary transition-colors h-8 w-8 rounded-full"
                        aria-label="Stop all sounds"
                        title="Stop All"
                        @click="store.stopAll"
                    >
                        <Trash2 :size="18" />
                    </Button>

                    <Button
                        variant="default"
                        size="icon"
                        class="h-12 w-12 rounded-full shadow-md hover:scale-105 active:scale-95 transition-all duration-300"
                        :aria-label="
                            store.hasActiveSounds && !store.allPaused
                                ? 'Pause all sounds'
                                : 'Resume all sounds'
                        "
                        @click="store.togglePauseAll"
                        :disabled="!store.hasActiveSounds"
                    >
                        <Pause
                            v-if="store.hasActiveSounds && !store.allPaused"
                            :size="24"
                            fill="currentColor"
                        />
                        <Play v-else :size="24" fill="currentColor" />
                    </Button>

                    <Button
                        variant="ghost"
                        size="icon"
                        class="hover:text-destructive transition-colors h-8 w-8 rounded-full"
                        aria-label="Stop current sound"
                        @click="
                            store.latestProgress &&
                            store.stopInstance(store.latestProgress.instance_id)
                        "
                        :disabled="!store.latestProgress"
                        title="Stop current"
                    >
                        <Square :size="18" fill="currentColor" />
                    </Button>
                </div>
            </div>

            <div
                class="flex items-center gap-4 w-[30%] justify-end relative h-full"
            >
                <VuMeter />

                <Button
                    variant="ghost"
                    size="icon"
                    class="rounded-full"
                    aria-label="Toggle active sounds"
                    @click="
                        store.isQueueExpanded = !store.isQueueExpanded
                    "
                    :class="{
                        'text-primary bg-primary/10': store.isQueueExpanded,
                    }"
                >
                    <ListMusic :size="18" />
                </Button>

                <div class="flex items-center gap-2 group/vol min-w-[150px]">
                    <Music :size="16" class="text-muted-foreground" />
                    <div class="w-24">
                        <Slider
                            :model-value="[store.masterVolume]"
                            :max="1"
                            :step="0.01"
                            @update:model-value="handleMasterVolume"
                        />
                    </div>
                    <span
                        class="text-[10px] font-mono w-8 text-right text-slate-900 dark:text-slate-100"
                        >{{ Math.round(store.masterVolume * 100) }}%</span
                    >
                </div>
            </div>
        </div>
    </footer>
</template>
