<script setup lang="ts">
import { useAudioStore } from "@/stores/audio";
import DeviceSelector from "@/components/DeviceSelector.vue";
import SettingsDialog from "@/components/SettingsDialog.vue";
import { Button } from "@/components/ui/button";
import { Moon, Sun } from "lucide-vue-next";
import { useDark, useToggle } from "@vueuse/core";
import logo from "@/assets/logo.png";

const store = useAudioStore();
const isDark = useDark();
const toggleDark = useToggle(isDark);

const handleToggleDark = () => {
    toggleDark();
};
</script>

<template>
    <header
        class="w-full p-6 flex justify-center fixed top-2 left-0 right-0 z-50 pointer-events-none"
    >
        <div
            class="island-navbar pointer-events-auto flex items-center justify-between gap-6 px-6 h-12 rounded-full border border-border bg-card/60 shadow-2xl min-w-[500px] max-w-[95%] transition-all duration-500 hover:scale-[1.01] hover:border-primary/20 text-slate-950 dark:text-white"
            :class="{ 'backdrop-blur-2xl': !store.reducedMotion }"
        >
            <h1
                class="text-base font-bold tracking-tight flex items-center gap-2 text-nowrap"
            >
                <img
                    :src="logo"
                    class="w-6 h-6 object-contain brightness-110"
                    alt="Claket Logo"
                />
                Claket
            </h1>

            <div class="h-5 w-[1px] bg-border/50"></div>

            <div class="flex items-center gap-4 flex-1">
                <DeviceSelector class="scale-90 flex-1" />
            </div>

            <div class="h-5 w-[1px] bg-border/50"></div>

            <div class="flex items-center gap-1">
                <SettingsDialog />

                <Button
                    variant="ghost"
                    size="icon"
                    class="rounded-full h-8 w-8 shrink-0"
                    :aria-label="
                        isDark ? 'Switch to light mode' : 'Switch to dark mode'
                    "
                    @click="handleToggleDark"
                >
                    <Moon v-if="isDark" :size="18" />
                    <Sun v-else :size="18" />
                </Button>
            </div>
        </div>
    </header>
</template>
