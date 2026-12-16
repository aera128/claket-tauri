<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useAudioStore } from "./stores/audio";
import { useKeyboardShortcuts } from "./composables/useKeyboardShortcuts";
import GlowButton from "./components/GlowButton.vue";
import TitleBar from "./components/TitleBar.vue";
import AppHeader from "./components/AppHeader.vue";
import PageHeader from "./components/PageHeader.vue";
import QueuePanel from "./components/QueuePanel.vue";
import PlayerBar from "./components/PlayerBar.vue";
import { Toaster } from "@/components/ui/sonner";
import { ScrollArea } from "@/components/ui/scroll-area";
import { listen } from "@tauri-apps/api/event";
import AuroraBackground from "@/components/ui/aurora-background/AuroraBackground.vue";
import { useDark } from "@vueuse/core";

interface FileDroppedPayload {
    path: string;
    x: number;
    y: number;
}

const store = useAudioStore();
const isDark = useDark();

useKeyboardShortcuts();

watch(isDark, (val) => {
    store.applyAccentColor(val);
    store.isDarkMode = val;
    store.saveSettings();
});

const gridRef = ref<HTMLElement | null>(null);

onMounted(async () => {
    await store.init();

    if (store.isDarkMode !== isDark.value) {
        isDark.value = store.isDarkMode;
    }

    listen<FileDroppedPayload>("file-dropped", (event) => {
        const { path, x, y } = event.payload;
        if (!gridRef.value) return;

        const rect = gridRef.value.getBoundingClientRect();
        const relativeX = x - rect.left;
        const relativeY = y - rect.top;

        if (
            relativeX >= 0 &&
            relativeX <= rect.width &&
            relativeY >= 0 &&
            relativeY <= rect.height
        ) {
            const colWidth = rect.width / 4;
            const rowHeight = rect.height / Math.ceil(store.itemsPerPage / 4);
            const col = Math.floor(relativeX / colWidth);
            const row = Math.floor(relativeY / rowHeight);

            store.updateButtonByCoords(store.currentPage, col, row, path);
        }
    });
});
</script>

<template>
    <AuroraBackground
        class="min-h-screen"
        :reduced-motion="store.reducedMotion"
        :accent-color="store.accentColor"
    >
        <TitleBar />
        <div class="w-full h-screen flex flex-col relative overflow-hidden">
            <AppHeader />

            <ScrollArea
                class="flex-1 w-full transition-all duration-500 h-[1px]"
                :class="{
                    'scale-95 opacity-50': store.isQueueExpanded,
                }"
            >
                <div
                    class="max-w-4xl mx-auto flex flex-col gap-6 p-6 pt-24 pb-32"
                >
                    <PageHeader />

                    <Transition
                        :name="
                            store.pageDirection === 'next'
                                ? 'page-next'
                                : 'page-prev'
                        "
                        mode="out-in"
                    >
                        <div
                            :key="store.currentPage"
                            ref="gridRef"
                            class="grid grid-cols-2 md:grid-cols-4 gap-4"
                        >
                            <GlowButton
                                v-for="btn in store.paginatedButtons"
                                :key="btn.id"
                                :id="btn.id"
                            />
                        </div>
                    </Transition>
                </div>
            </ScrollArea>

            <Transition name="slide-up">
                <QueuePanel v-if="store.isQueueExpanded" />
            </Transition>

            <PlayerBar />
            <Toaster />
        </div>
    </AuroraBackground>
</template>

<style>
:root {
    font-family: ui-sans-serif, system-ui, -apple-system, "Segoe UI",
        Helvetica, Arial, sans-serif;
}
body {
    margin: 0;
    padding: 0;
}

.slide-up-enter-active,
.slide-up-leave-active {
    transition: transform 0.5s cubic-bezier(0.32, 0.72, 0, 1);
}

.slide-up-enter-from,
.slide-up-leave-to {
    transform: translateY(100%);
}

/* Page navigation - next (slide left) */
.page-next-enter-active,
.page-next-leave-active {
    transition: all 0.15s ease-out;
}

.page-next-enter-from {
    opacity: 0;
    transform: translateX(20px);
}

.page-next-leave-to {
    opacity: 0;
    transform: translateX(-20px);
}

/* Page navigation - prev (slide right) */
.page-prev-enter-active,
.page-prev-leave-active {
    transition: all 0.15s ease-out;
}

.page-prev-enter-from {
    opacity: 0;
    transform: translateX(-20px);
}

.page-prev-leave-to {
    opacity: 0;
    transform: translateX(20px);
}
</style>
