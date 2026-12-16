<script setup lang="ts">
import { ref } from "vue";
import { useAudioStore } from "@/stores/audio";
import { Button } from "@/components/ui/button";
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from "@/components/ui/alert-dialog";
import Input from "@/components/ui/Input.vue";
import {
    ChevronLeft,
    ChevronRight,
    Trash2,
    Plus,
    Pencil,
} from "lucide-vue-next";

const store = useAudioStore();

const isPageRenameOpen = ref(false);
const newPageName = ref("");

const openPageRename = () => {
    newPageName.value =
        store.pageNames[store.currentPage] || `Page ${store.currentPage + 1}`;
    isPageRenameOpen.value = true;
};

const handlePageRename = () => {
    if (newPageName.value.trim()) {
        store.updatePageName(store.currentPage, newPageName.value.trim());
    }
    isPageRenameOpen.value = false;
};
</script>

<template>
    <div class="flex items-center justify-between px-2">
        <h2
            class="text-xl font-bold text-slate-900 dark:text-slate-100 flex items-center gap-2 group cursor-pointer"
            role="button"
            tabindex="0"
            aria-label="Rename current page"
            @click="openPageRename"
            @keydown.enter.prevent="openPageRename"
            @keydown.space.prevent="openPageRename"
        >
            <span class="w-2 h-2 rounded-full bg-primary animate-pulse"></span>
            {{
                store.pageNames[store.currentPage] ||
                `Page ${store.currentPage + 1}`
            }}
            <Pencil
                :size="14"
                class="opacity-0 group-hover:opacity-50 transition-opacity"
            />
        </h2>
        <div
            class="flex items-center gap-2 bg-card/40 p-1 rounded-full border border-border"
        >
            <Button
                variant="ghost"
                size="icon"
                class="rounded-full h-8 w-8 text-primary"
                aria-label="Previous page"
                @click="store.prevPage"
                :disabled="store.currentPage === 0"
            >
                <ChevronLeft :size="16" />
            </Button>
            <div class="flex items-center gap-1 px-2">
                <button
                    v-for="p in store.totalPages"
                    :key="p"
                    type="button"
                    @click="store.setPage(p - 1)"
                    class="relative w-2 h-2 rounded-full transition-all duration-300 before:absolute before:-inset-2 before:content-['']"
                    :class="
                        store.currentPage === p - 1
                            ? 'bg-primary w-6'
                            : 'bg-muted-foreground/30 hover:bg-muted-foreground/50'
                    "
                    :aria-label="`Go to page ${p}`"
                    :aria-current="
                        store.currentPage === p - 1 ? 'page' : undefined
                    "
                ></button>
            </div>
            <Button
                variant="ghost"
                size="icon"
                class="rounded-full h-8 w-8 text-primary"
                aria-label="Next page"
                @click="store.nextPage"
                :disabled="store.currentPage === store.totalPages - 1"
            >
                <ChevronRight :size="16" />
            </Button>
            <div class="h-4 w-[1px] bg-border mx-1"></div>

            <AlertDialog>
                <AlertDialogTrigger as-child>
                    <Button
                        variant="ghost"
                        size="icon"
                        class="rounded-full h-8 w-8 hover:bg-destructive/10 hover:text-destructive transition-colors text-primary/40"
                        title="Delete Page"
                        aria-label="Delete page"
                    >
                        <Trash2 :size="16" />
                    </Button>
                </AlertDialogTrigger>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle
                            >Are you absolutely sure?</AlertDialogTitle
                        >
                        <AlertDialogDescription>
                            This will permanently delete the current page and
                            all its configured sound buttons. This action
                            cannot be undone.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                            @click="store.removeCurrentPage"
                            class="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                        >
                            Delete Page
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>

            <Button
                variant="ghost"
                size="icon"
                class="rounded-full h-8 w-8 hover:bg-primary/10 hover:text-primary transition-colors text-primary/40"
                @click="store.addPage"
                title="Add Page"
                aria-label="Add page"
            >
                <Plus :size="16" />
            </Button>
        </div>
    </div>

    <AlertDialog v-model:open="isPageRenameOpen">
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>Rename Page</AlertDialogTitle>
                <AlertDialogDescription>
                    Enter a new name for this page.
                </AlertDialogDescription>
            </AlertDialogHeader>
            <div class="py-4">
                <Input
                    v-model="newPageName"
                    placeholder="Page name"
                    @keyup.enter="handlePageRename"
                />
            </div>
            <AlertDialogFooter>
                <AlertDialogCancel>Cancel</AlertDialogCancel>
                <AlertDialogAction @click="handlePageRename"
                    >Rename</AlertDialogAction
                >
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
</template>
