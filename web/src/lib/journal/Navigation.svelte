<script module lang="ts">
  import { Grip, CalendarDays, ChartColumn, Menu } from "@lucide/svelte";

  const tabs = [
    ["Track", Grip],
    ["Timeline", CalendarDays],
    ["Stats", ChartColumn],
    ["More", Menu],
  ] as const;
  export type Tab = (typeof tabs)[number][0];
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  let { tab = $bindable(), children }: { tab: Tab; children: Snippet } = $props();
</script>

<header class="navigation">
  <h1
    class="hidden items-center gap-3 px-3 pt-4 pb-9 text-2xl font-extrabold tracking-tight lg:flex"
  >
    <img src={import.meta.env.BASE_URL + "icons/icon.svg"} width="48" height="48" alt="" />Tymeit
  </h1>
  <nav aria-label="Main">
    {#each tabs as [name, Icon] (name)}
      <button aria-current={tab === name ? "page" : undefined} onclick={() => (tab = name)}>
        <Icon size={23} strokeWidth={name === "Track" ? 3 : 1.8} />{name}
      </button>
    {/each}
  </nav>
  <div class="mt-auto hidden lg:block">
    {@render children()}
  </div>
</header>
