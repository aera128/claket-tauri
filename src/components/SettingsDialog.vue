<script setup lang="ts">
import { useAudioStore, ACCENT_COLORS } from "@/stores/audio";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import {
    Dialog,
    DialogContent,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from "@/components/ui/dialog";
import {
    Settings,
    Monitor,
    Laptop,
    AlignLeft,
    AlignRight,
} from "lucide-vue-next";
import { useDark } from "@vueuse/core";

const store = useAudioStore();
const isDark = useDark();

const accentColors = Object.entries(ACCENT_COLORS).map(([name, values]) => ({
    name,
    ...values,
}));
</script>

<template>
    <Dialog>
        <DialogTrigger as-child>
            <Button
                variant="ghost"
                size="icon"
                class="rounded-full h-8 w-8 shrink-0"
                aria-label="Open settings"
            >
                <Settings :size="18" />
            </Button>
        </DialogTrigger>
        <DialogContent class="sm:max-w-[425px]">
            <DialogHeader>
                <DialogTitle>Settings</DialogTitle>
            </DialogHeader>
            <div class="grid gap-6 py-4">
                <div class="flex items-center justify-between">
                    <div class="space-y-0.5">
                        <div class="text-sm font-medium">Reduced Motion</div>
                        <div class="text-xs text-muted-foreground">
                            Disable background animations
                        </div>
                    </div>
                    <Switch
                        :model-value="store.reducedMotion"
                        @update:model-value="store.setReducedMotion"
                    />
                </div>
                <div class="space-y-3">
                    <div class="text-sm font-medium">Layout Style</div>
                    <div class="grid grid-cols-2 gap-2">
                        <Button
                            variant="outline"
                            class="justify-start gap-2 h-12"
                            :class="{
                                'border-primary bg-primary/5':
                                    store.titlebarStyle === 'windows',
                            }"
                            @click="store.setTitlebarStyle('windows')"
                        >
                            <Monitor :size="16" />
                            <div class="text-left">
                                <div class="text-xs font-bold">Windows</div>
                                <div class="text-[10px] text-muted-foreground">
                                    Controls on right
                                </div>
                            </div>
                        </Button>
                        <Button
                            variant="outline"
                            class="justify-start gap-2 h-12"
                            :class="{
                                'border-primary bg-primary/5':
                                    store.titlebarStyle === 'mac',
                            }"
                            @click="store.setTitlebarStyle('mac')"
                        >
                            <Laptop :size="16" />
                            <div class="text-left">
                                <div class="text-xs font-bold">macOS</div>
                                <div class="text-[10px] text-muted-foreground">
                                    Controls on left
                                </div>
                            </div>
                        </Button>
                    </div>
                </div>
                <div class="space-y-3">
                    <div class="text-sm font-medium">Controls Position</div>
                    <div class="grid grid-cols-2 gap-2">
                        <Button
                            variant="outline"
                            class="justify-start gap-2 h-12"
                            :class="{
                                'border-primary bg-primary/5':
                                    store.controlsSide === 'left',
                            }"
                            @click="store.setControlsSide('left')"
                        >
                            <AlignLeft :size="16" />
                            <div class="text-left">
                                <div class="text-xs font-bold">Left Side</div>
                            </div>
                        </Button>
                        <Button
                            variant="outline"
                            class="justify-start gap-2 h-12"
                            :class="{
                                'border-primary bg-primary/5':
                                    store.controlsSide === 'right',
                            }"
                            @click="store.setControlsSide('right')"
                        >
                            <AlignRight :size="16" />
                            <div class="text-left">
                                <div class="text-xs font-bold">Right Side</div>
                            </div>
                        </Button>
                    </div>
                </div>
                <div class="space-y-3">
                    <div class="text-sm font-medium">Accent Color</div>
                    <div class="grid grid-cols-6 gap-2">
                        <button
                            v-for="color in accentColors"
                            :key="color.name"
                            type="button"
                            @click="store.setAccentColor(color.name, isDark)"
                            class="w-10 h-10 rounded-full border-2 transition-all hover:scale-110 flex items-center justify-center overflow-hidden p-0"
                            :class="
                                store.accentColor === color.name
                                    ? 'border-foreground ring-2 ring-primary/20'
                                    : 'border-transparent'
                            "
                            :title="color.name"
                            :aria-label="`Accent color ${color.name}`"
                            :aria-pressed="store.accentColor === color.name"
                        >
                            <div class="w-full h-full flex flex-col">
                                <div
                                    class="flex-1 w-full"
                                    :style="{
                                        backgroundColor: color.light,
                                    }"
                                ></div>
                                <div
                                    class="flex-1 w-full"
                                    :style="{
                                        backgroundColor: color.dark,
                                    }"
                                ></div>
                            </div>
                        </button>
                    </div>
                </div>
            </div>
        </DialogContent>
    </Dialog>
</template>
