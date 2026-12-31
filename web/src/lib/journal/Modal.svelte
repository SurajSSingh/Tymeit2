<script lang="ts">
  import { X } from "@lucide/svelte";
  import { onMount, type Snippet } from "svelte";
  let {
    title,
    close,
    children,
    error = "",
  }: { title: string; close: () => void; children: Snippet; error?: string } = $props();
  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
</script>

<dialog
  bind:this={dialog}
  aria-label={title}
  oncancel={close}
  class="m-auto max-h-[90dvh] w-[min(92vw,440px)] rounded-3xl bg-card p-6 text-ink shadow-xl backdrop:bg-slate-950/35"
>
  <div class="mb-5 flex items-center justify-between gap-3">
    <h2 class="text-xl font-bold">{title}</h2>
    <button class="icon" aria-label="Close" onclick={close}><X size={20} /></button>
  </div>
  {@render children()}
  {#if error}<p role="alert" class="mt-4 text-sm text-red-600">{error}</p>{/if}
</dialog>
