<script setup lang="ts">
import { useAudioStore, type AudioProgress } from "@/stores/audio";
import { useSeek } from "@/composables/useSeek";
import { Button } from "@/components/ui/button";
import { Slider } from "@/components/ui/slider";
import { Music, Pause, Play, Square } from "lucide-vue-next";
import { formatDuration } from "@/lib/utils";

const props = defineProps<{
    item: AudioProgress;
}>();

const store = useAudioStore();
const { localSeekValue, handleSeek, handleSeekStart, handleSeekEnd } =
    useSeek();
</script>

<template>
    <div
        class="bg-card border rounded-xl p-4 flex flex-col gap-3 group animate-in slide-in-from-bottom-2 duration-300"
    >
        <div class="flex items-center justify-between">
            <div class="flex items-center gap-4">
                <div
                    class="w-10 h-10 bg-primary/10 rounded flex items-center justify-center text-primary"
                >
                    <Music
                        :size="20"
                        :class="{
                            'animate-pulse': !props.item.is_paused,
                        }"
                    />
                </div>
                <div>
                    <div class="font-bold text-lg leading-tight">
                        {{ props.item.name }}
                    </div>
                    <div
                        class="text-xs text-muted-foreground font-mono uppercase tracking-widest text-nowrap text-[10px]"
                    >
                        ID: {{ props.item.instance_id }} •
                        {{ formatDuration(props.item.position_ms) }} /
                        {{ formatDuration(props.item.duration_ms) }}
                    </div>
                </div>
            </div>
            <div class="flex items-center gap-2 shrink-0">
                <Button
                    variant="outline"
                    size="icon"
                    class="rounded-full"
                    :aria-label="
                        props.item.is_paused
                            ? `Resume ${props.item.name}`
                            : `Pause ${props.item.name}`
                    "
                    @click="store.togglePauseInstance(props.item.instance_id)"
                >
                    <Pause
                        v-if="!props.item.is_paused"
                        :size="18"
                        fill="currentColor"
                    />
                    <Play v-else :size="18" fill="currentColor" />
                </Button>
                <Button
                    variant="destructive"
                    size="icon"
                    class="rounded-full"
                    :aria-label="`Stop ${props.item.name}`"
                    @click="store.stopInstance(props.item.instance_id)"
                >
                    <Square :size="16" fill="currentColor" />
                </Button>
            </div>
        </div>

        <div class="flex items-center gap-4 px-2">
            <Slider
                :model-value="
                    store.seekingInstanceId === props.item.instance_id &&
                    localSeekValue !== null
                        ? [localSeekValue]
                        : [props.item.position_ms]
                "
                :max="props.item.duration_ms"
                :step="1"
                @update:modelValue="
                    (v) => handleSeek(props.item.instance_id, v)
                "
                @pointerdown.capture="
                    handleSeekStart(props.item.instance_id)
                "
                @pointerup="handleSeekEnd(props.item.instance_id)"
            />
        </div>
    </div>
</template>
