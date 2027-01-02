<script lang="ts">
  import { X } from "@lucide/svelte";
  import { onMount, type Snippet } from "svelte";
  let {
    title,
    close,
    children,
    error = "",
    locked = false,
  }: {
    title: string;
    close: () => void;
    children: Snippet;
    error?: string;
    locked?: boolean;
  } = $props();
  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
</script>

<dialog
  bind:this={dialog}
  aria-label={title}
  oncancel={(event) => {
    event.preventDefault();
    if (!locked) close();
  }}
  class="mx-auto mt-auto mb-4 max-h-[90dvh] w-[min(95vw,440px)] rounded-[1.2rem] bg-canvas p-5 sm:my-auto sm:p-6 text-ink shadow-xl backdrop:bg-slate-950/30 backdrop:backdrop-blur-sm"
>
  <div class="mb-5 flex items-center justify-between gap-3">
    <h2 class="text-xl font-bold">{title}</h2>
    <button class="icon" aria-label="Close" disabled={locked} onclick={close}>
      <X size={20} />
    </button>
  </div>
  {@render children()}
  {#if error}<p role="alert" class="mt-4 text-sm text-red-600">{error}</p>{/if}
</dialog>
