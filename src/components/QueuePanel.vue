<script setup lang="ts">
import { useAudioStore } from "@/stores/audio";
import QueueItem from "@/components/QueueItem.vue";
import { Button } from "@/components/ui/button";
import { ListMusic, ChevronDown, Music } from "lucide-vue-next";

const store = useAudioStore();
</script>

<template>
    <div
        class="fixed inset-0 z-30 bg-background/60 flex flex-col pt-20"
        :class="{ 'backdrop-blur-xl': !store.reducedMotion }"
    >
        <div
            class="flex-1 overflow-y-auto p-8 max-w-4xl mx-auto w-full text-slate-950 dark:text-white"
        >
            <div class="flex items-center justify-between mb-8">
                <h2 class="text-3xl font-bold flex items-center gap-3">
                    <ListMusic :size="32" class="text-primary" />
                    Active Sounds
                </h2>
                <Button
                    variant="ghost"
                    size="icon"
                    aria-label="Close active sounds"
                    @click="store.isQueueExpanded = false"
                >
                    <ChevronDown :size="32" />
                </Button>
            </div>

            <div
                v-if="store.queueList.length === 0"
                class="flex flex-col items-center justify-center h-64 text-muted-foreground gap-4"
            >
                <Music :size="48" class="opacity-20" />
                <p>No sounds are currently playing</p>
            </div>

            <div class="space-y-4">
                <QueueItem
                    v-for="item in store.queueList"
                    :key="item.instance_id"
                    :item="item"
                />
            </div>
        </div>
    </div>
</template>
