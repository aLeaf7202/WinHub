<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";

  let { children } = $props();

  interface AppStatus {
    version: string;
    db_path: string;
    db_ok: boolean;
    journal_mode: string;
  }

  let status = $state<AppStatus | null>(null);
  let now = $state(new Date());

  const navItems = [
    { href: "/", label: "Dashboard", icon: "grid" },
    { href: "/apps", label: "Apps", icon: "apps" },
    { href: "/monitor", label: "Monitor", icon: "activity" },
    { href: "/controls", label: "Controls", icon: "sliders" },
    { href: "/clock", label: "Clock", icon: "clock" },
    { href: "/notes", label: "Notes", icon: "note" },
    { href: "/calendar", label: "Calendar", icon: "calendar" },
    { href: "/email", label: "Email", icon: "mail" },
  ] as const;

  const currentTitle = $derived(() => {
    const path = page.url.pathname;
    if (path === "/settings") return "Settings";
    return navItems.find((item) => item.href === path)?.label ?? "WinHub";
  });

  const settingsActive = $derived(page.url.pathname === "/settings");

  onMount(() => {
    const timer = setInterval(() => {
      now = new Date();
    }, 1000);

    invoke<AppStatus>("get_app_status")
      .then((res) => {
        status = res;
      })
      .catch(() => {
        status = null;
      });

    return () => clearInterval(timer);
  });

  const formattedTime = $derived(
    now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
  );
</script>

<div class="flex h-screen w-screen overflow-hidden bg-[#0b0f17] text-slate-200">
  <!-- Sidebar -->
  <aside class="flex w-56 shrink-0 flex-col border-r border-slate-800/80 bg-[#0f1522]">
    <div class="flex h-14 items-center justify-between border-b border-slate-800/80 px-4">
      <div class="flex items-center gap-2.5">
        <div
          class="flex h-7 w-7 items-center justify-center rounded-lg bg-sky-500/20 text-sky-400 ring-1 ring-sky-500/40"
        >
          <span class="text-sm font-bold">W</span>
        </div>
        <span class="text-sm font-semibold tracking-wide text-slate-100">WinHub</span>
      </div>
      <span class="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] font-medium text-slate-400">
        v0.1
      </span>
    </div>

    <nav class="flex-1 space-y-1 overflow-y-auto px-2.5 py-3">
      {#each navItems as item}
        {@const active = page.url.pathname === item.href}
        <a
          href={item.href}
          class="flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors {active
            ? 'bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/30'
            : 'text-slate-400 hover:bg-slate-800/60 hover:text-slate-200'}"
        >
          <span class="h-1.5 w-1.5 rounded-full {active ? 'bg-sky-400' : 'bg-slate-600'}"></span>
          <span>{item.label}</span>
        </a>
      {/each}
    </nav>

    <div class="border-t border-slate-800/80 p-2.5">
      <a
        href="/settings"
        class="flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors {settingsActive
          ? 'bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/30'
          : 'text-slate-400 hover:bg-slate-800/60 hover:text-slate-200'}"
      >
        <span class="h-1.5 w-1.5 rounded-full {settingsActive ? 'bg-sky-400' : 'bg-slate-600'}"></span>
        <span>Settings</span>
      </a>
    </div>
  </aside>

  <!-- Main Column -->
  <div class="flex min-w-0 flex-1 flex-col">
    <!-- Status Header -->
    <header
      class="flex h-14 shrink-0 items-center justify-between border-b border-slate-800/80 bg-[#0d121d]/90 px-6"
    >
      <h1 class="text-base font-semibold text-slate-100">{currentTitle()}</h1>

      <div class="flex items-center gap-3 text-xs">
        <div
          class="flex items-center gap-2 rounded-full border border-slate-800 bg-slate-900/80 px-3 py-1 text-slate-300"
        >
          <span
            class="h-2 w-2 rounded-full {status?.db_ok ? 'bg-emerald-400' : 'bg-amber-400'}"
          ></span>
          <span>
            {status?.db_ok ? `SQLite (${status.journal_mode.toUpperCase()})` : "Connecting..."}
          </span>
        </div>

        <div
          class="rounded-full border border-slate-800 bg-slate-900/80 px-3 py-1 font-medium text-slate-300 tabular-nums"
        >
          {formattedTime}
        </div>
      </div>
    </header>

    <!-- Page Content -->
    <main class="flex-1 overflow-y-auto p-6">
      {@render children()}
    </main>
  </div>
</div>
