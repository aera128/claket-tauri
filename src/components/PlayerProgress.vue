<script setup lang="ts">
import { computed } from "vue";
import { useAudioStore } from "@/stores/audio";
import { useSeek } from "@/composables/useSeek";
import { Slider } from "@/components/ui/slider";

const store = useAudioStore();
const { localSeekValue, handleSeek, handleSeekStart, handleSeekEnd } =
    useSeek();

const progressPercent = computed(() => {
    const latest = store.latestProgress;
    if (!latest || latest.duration_ms <= 0) return 0;

    const position =
        store.seekingInstanceId === latest.instance_id &&
        localSeekValue.value !== null
            ? localSeekValue.value
            : latest.position_ms;
    return Math.min(100, Math.max(0, (position / latest.duration_ms) * 100));
});
</script>

<template>
    <div class="w-full h-1 bg-accent/30 relative cursor-pointer group">
        <Slider
            v-if="store.latestProgress"
            class="absolute -top-2 left-0 w-full h-5 opacity-0 group-hover:opacity-100 transition-opacity z-10"
            :model-value="
                store.seekingInstanceId ===
                    store.latestProgress.instance_id &&
                localSeekValue !== null
                    ? [localSeekValue]
                    : [store.latestProgress.position_ms]
            "
            :max="store.latestProgress.duration_ms"
            :step="1"
            @update:modelValue="
                (v) => handleSeek(store.latestProgress!.instance_id, v)
            "
            @pointerdown.capture="
                handleSeekStart(store.latestProgress!.instance_id)
            "
            @pointerup="handleSeekEnd(store.latestProgress!.instance_id)"
        />
        <div
            v-if="store.latestProgress"
            class="h-full bg-primary relative transition-transform duration-100 ease-linear origin-left pointer-events-none"
            :style="{ transform: `scaleX(${progressPercent / 100})` }"
        ></div>
    </div>
</template>
