import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useAudioStore } from "@/stores/audio";

/**
 * Shared seek interaction state for a progress slider.
 * Pauses playback while dragging and resumes it afterwards if needed.
 */
export function useSeek() {
  const store = useAudioStore();
  const localSeekValue = ref<number | null>(null);
  const wasPlayingBeforeSeek = new Map<number, boolean>();

  const handleSeek = (instanceId: number, v: number[]) => {
    const value = v[0];
    if (
      typeof value === "number" &&
      store.seekingInstanceId === instanceId
    ) {
      localSeekValue.value = value;
    }
  };

  const handleSeekStart = async (instanceId: number) => {
    const item = store.activeProgresses.get(instanceId);
    if (!item) return;

    store.seekingInstanceId = instanceId;
    localSeekValue.value = item.position_ms;

    const wasPlaying = !item.is_paused;
    wasPlayingBeforeSeek.set(instanceId, wasPlaying);

    if (wasPlaying) {
      await store.togglePauseInstance(instanceId);
    }
  };

  const handleSeekEnd = async (instanceId: number) => {
    const item = store.activeProgresses.get(instanceId);
    const wasPlaying = wasPlayingBeforeSeek.get(instanceId);

    if (item && localSeekValue.value !== null) {
      const finalPos = localSeekValue.value;

      store.seekRecovery.set(instanceId, finalPos);

      await invoke("seek_instance", {
        instanceId,
        positionMs: Math.round(finalPos),
      });
      item.position_ms = finalPos;
    }

    if (wasPlaying && item && item.is_paused) {
      await store.togglePauseInstance(instanceId);
    }

    wasPlayingBeforeSeek.delete(instanceId);
    store.seekingInstanceId = null;
    localSeekValue.value = null;
  };

  return { localSeekValue, handleSeek, handleSeekStart, handleSeekEnd };
}
